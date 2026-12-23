use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    CommunityRepository, ContactSettings, Conversation, DomainError, DomainResult, Message,
    NeighborRecord, Notification, PaginatedResult, PaginationOptions, Post, SealedMessage,
    SettingsChange, Tie,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::news::CHANNEL;
use crate::repositories::shared::{
    Columns, count, insert_notifications, internal, orphaned, window,
};
use crate::types::DbPool;

/// Residents with what `$1` and they chose about each other. `$2` narrows it to one of them.
const NEIGHBORS: &str = "SELECT residents.user_id, residents.labels, \
       coalesce(messages, true) AS messages, coalesce(calls, false) AS calls, \
       coalesce(announcements, true) AS announcements, coalesce(tickets, true) AS tickets, \
       phone, \
       EXISTS (SELECT FROM neighbor_ties WHERE neighbor_ties.user_id = $1 \
         AND other_id = residents.user_id AND kind = 'block') AS blocked, \
       EXISTS (SELECT FROM neighbor_ties WHERE neighbor_ties.user_id = residents.user_id \
         AND other_id = $1 AND kind = 'block') AS blocks_viewer, \
       EXISTS (SELECT FROM neighbor_ties WHERE neighbor_ties.user_id = $1 \
         AND other_id = residents.user_id AND kind = 'follow') AS followed \
     FROM ( \
       SELECT user_id, array_agg(label ORDER BY lower(label)) AS labels \
       FROM household_members JOIN households ON households.id = household_id \
       WHERE archived_at IS NULL AND user_id <> $1 AND ($2::uuid IS NULL OR user_id = $2) \
       GROUP BY user_id \
     ) AS residents \
     LEFT JOIN contact_settings ON contact_settings.user_id = residents.user_id";

/// Neighbors' posts are hidden across a block, in both directions. Announcements never are.
const VISIBLE_POSTS: &str = "FROM posts WHERE (announcement OR author_id IS NULL OR NOT EXISTS ( \
       SELECT FROM neighbor_ties WHERE kind = 'block' \
         AND ((user_id = $1 AND other_id = author_id) OR (user_id = author_id AND other_id = $1)))) \
     AND ($2::text IS NULL OR strpos(lower(concat_ws(' ', title, body)), $2) > 0)";

#[derive(Clone, Debug)]
pub struct SqlxCommunityRepository {
    pool: DbPool,
}

impl SqlxCommunityRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn settings(row: &PgRow) -> sqlx::Result<ContactSettings> {
    Ok(ContactSettings {
        messages: row.try_get("messages")?,
        calls: row.try_get("calls")?,
        announcements: row.try_get("announcements")?,
        tickets: row.try_get("tickets")?,
        phone: row.try_get("phone")?,
    })
}

fn neighbor(row: &PgRow) -> sqlx::Result<NeighborRecord> {
    Ok(NeighborRecord {
        user_id: row.try_get("user_id")?,
        households: row.try_get("labels")?,
        settings: settings(row)?,
        blocked: row.try_get("blocked")?,
        blocks_viewer: row.try_get("blocks_viewer")?,
        followed: row.try_get("followed")?,
    })
}

fn message(row: &PgRow) -> sqlx::Result<Message> {
    Ok(Message {
        sender_id: row.try_get("sender_id")?,
        recipient_id: row.try_get("recipient_id")?,
        content: SealedMessage {
            id: row.try_get("id")?,
            group_id: row.try_get("group_id")?,
            kid: row.try_get("kid")?,
            sealed: row.try_get("sealed")?,
        },
        created_at: row.time("created_at")?,
        read_at: row.optional_time("read_at")?,
    })
}

fn post(row: &PgRow) -> sqlx::Result<Post> {
    Ok(Post {
        id: row.try_get("id")?,
        author_id: row.try_get("author_id")?,
        announcement: row.try_get("announcement")?,
        title: row.try_get("title")?,
        body: row.try_get("body")?,
        created_at: row.time("created_at")?,
    })
}

fn tie_label(tie: Tie) -> &'static str {
    match tie {
        Tie::Block => "block",
        Tie::Follow => "follow",
    }
}

#[async_trait]
impl CommunityRepository for SqlxCommunityRepository {
    async fn settings(&self, user_id: Uuid) -> DomainResult<ContactSettings> {
        let found = sqlx::query("SELECT * FROM contact_settings WHERE user_id = $1")
            .bind(user_id)
            .try_map(|row| settings(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.community.settings.failed"))?;
        Ok(found.unwrap_or_default())
    }

    async fn update_settings(
        &self,
        user_id: Uuid,
        change: &SettingsChange,
    ) -> DomainResult<ContactSettings> {
        sqlx::query(
            "INSERT INTO contact_settings AS current \
             (user_id, messages, calls, announcements, tickets, phone) \
             VALUES ($1, coalesce($2, true), coalesce($3, false), coalesce($4, true), \
               coalesce($5, true), nullif($6, '')) \
             ON CONFLICT (user_id) DO UPDATE SET \
               messages = coalesce($2, current.messages), \
               calls = coalesce($3, current.calls), \
               announcements = coalesce($4, current.announcements), \
               tickets = coalesce($5, current.tickets), \
               phone = nullif(coalesce($6, current.phone), '') \
             RETURNING *",
        )
        .bind(user_id)
        .bind(change.messages)
        .bind(change.calls)
        .bind(change.announcements)
        .bind(change.tickets)
        .bind(&change.phone)
        .try_map(|row| settings(&row))
        .fetch_one(&self.pool)
        .await
        .map_err(internal("database.community.update-settings.failed"))
    }

    async fn neighbors(&self, viewer: Uuid) -> DomainResult<Vec<NeighborRecord>> {
        sqlx::query(NEIGHBORS)
            .bind(viewer)
            .bind(None::<Uuid>)
            .try_map(|row| neighbor(&row))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.community.neighbors.failed"))
    }

    async fn neighbor(&self, viewer: Uuid, user_id: Uuid) -> DomainResult<Option<NeighborRecord>> {
        sqlx::query(NEIGHBORS)
            .bind(viewer)
            .bind(Some(user_id))
            .try_map(|row| neighbor(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.community.neighbor.failed"))
    }

    async fn tie(&self, user_id: Uuid, other: Uuid, tie: Tie, now: Timestamp) -> DomainResult<()> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            sqlx::query(
                "INSERT INTO neighbor_ties (created_at, user_id, other_id, kind) \
                 VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
            )
            .bind(now.to_sqlx())
            .bind(user_id)
            .bind(other)
            .bind(tie_label(tie))
            .execute(&mut *transaction)
            .await?;
            if tie == Tie::Block {
                sqlx::query(
                    "DELETE FROM neighbor_ties WHERE kind = 'follow' \
                     AND ((user_id = $1 AND other_id = $2) OR (user_id = $2 AND other_id = $1))",
                )
                .bind(user_id)
                .bind(other)
                .execute(&mut *transaction)
                .await?;
            }
            transaction.commit().await
        };
        save.await.map_err(|error| {
            if orphaned(&error) {
                DomainError::not_found("Neighbor", other.to_string())
            } else {
                DomainError::internal("database.community.tie.failed", error)
            }
        })
    }

    async fn untie(&self, user_id: Uuid, other: Uuid, tie: Tie) -> DomainResult<()> {
        sqlx::query("DELETE FROM neighbor_ties WHERE user_id = $1 AND other_id = $2 AND kind = $3")
            .bind(user_id)
            .bind(other)
            .bind(tie_label(tie))
            .execute(&self.pool)
            .await
            .map_err(internal("database.community.untie.failed"))?;
        Ok(())
    }

    async fn sent_since(&self, sender_id: Uuid, since: Timestamp) -> DomainResult<u32> {
        let sent: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM messages WHERE sender_id = $1 AND created_at > $2",
        )
        .bind(sender_id)
        .bind(since.to_sqlx())
        .fetch_one(&self.pool)
        .await
        .map_err(internal("database.community.sent-since.failed"))?;
        Ok(u32::try_from(sent).unwrap_or(u32::MAX))
    }

    async fn insert_message(&self, message: &Message) -> DomainResult<bool> {
        let saved = sqlx::query(
            "WITH saved AS ( \
               INSERT INTO messages (created_at, id, sender_id, recipient_id, group_id, kid, sealed) \
               VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (id) DO NOTHING \
               RETURNING sender_id, recipient_id \
             ) SELECT pg_notify($8, json_build_object('type', 'message', \
               'sender_id', sender_id, 'recipient_id', recipient_id)::text) FROM saved",
        )
        .bind(message.created_at.to_sqlx())
        .bind(message.content.id)
        .bind(message.sender_id)
        .bind(message.recipient_id)
        .bind(message.content.group_id)
        .bind(&message.content.kid)
        .bind(&message.content.sealed)
        .bind(CHANNEL)
        .execute(&self.pool)
        .await
        .map_err(internal("database.community.insert-message.failed"))?;
        Ok(saved.rows_affected() == 1)
    }

    async fn conversations(
        &self,
        user_id: Uuid,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Conversation>> {
        let (limit, offset) = window(page);
        let rows = sqlx::query(
            "SELECT last.*, (SELECT count(*) FROM messages \
               WHERE recipient_id = $1 AND sender_id = last.other_id AND read_at IS NULL \
             ) AS unread FROM ( \
               SELECT DISTINCT ON (other_id) * FROM ( \
                 SELECT *, recipient_id AS other_id FROM messages WHERE sender_id = $1 \
                 UNION ALL \
                 SELECT *, sender_id AS other_id FROM messages WHERE recipient_id = $1 \
               ) AS own ORDER BY other_id, created_at DESC, id DESC \
             ) AS last ORDER BY created_at DESC, id DESC LIMIT $2 OFFSET $3",
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .try_map(|row| {
            Ok(Conversation {
                user_id: row.try_get("other_id")?,
                name: None,
                last: message(&row)?,
                unread: row.unsigned("unread")?,
            })
        })
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(
            "SELECT count(*) FROM ( \
               SELECT recipient_id FROM messages WHERE sender_id = $1 \
               UNION SELECT sender_id FROM messages WHERE recipient_id = $1 \
             ) AS others",
        )
        .bind(user_id)
        .fetch_one(&self.pool);
        let (items, total) = tokio::try_join!(rows, total)
            .map_err(internal("database.community.conversations.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn messages(
        &self,
        user_id: Uuid,
        other: Uuid,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Message>> {
        let (limit, offset) = window(page);
        let rows = sqlx::query(
            "SELECT * FROM messages WHERE (sender_id = $1 AND recipient_id = $2) \
               OR (sender_id = $2 AND recipient_id = $1) \
             ORDER BY created_at DESC, id DESC LIMIT $3 OFFSET $4",
        )
        .bind(user_id)
        .bind(other)
        .bind(limit)
        .bind(offset)
        .try_map(|row| message(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(
            "SELECT count(*) FROM messages WHERE (sender_id = $1 AND recipient_id = $2) \
             OR (sender_id = $2 AND recipient_id = $1)",
        )
        .bind(user_id)
        .bind(other)
        .fetch_one(&self.pool);
        let (items, total) = tokio::try_join!(rows, total)
            .map_err(internal("database.community.messages.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn read_messages(&self, user_id: Uuid, other: Uuid, now: Timestamp) -> DomainResult<()> {
        sqlx::query(
            "UPDATE messages SET read_at = $3 \
             WHERE recipient_id = $1 AND sender_id = $2 AND read_at IS NULL",
        )
        .bind(user_id)
        .bind(other)
        .bind(now.to_sqlx())
        .execute(&self.pool)
        .await
        .map_err(internal("database.community.read-messages.failed"))?;
        Ok(())
    }

    async fn announcement_readers(&self) -> DomainResult<Vec<Uuid>> {
        sqlx::query_scalar(
            "SELECT DISTINCT household_members.user_id FROM household_members \
             JOIN households ON households.id = household_id \
             LEFT JOIN contact_settings USING (user_id) \
             WHERE archived_at IS NULL AND coalesce(announcements, true)",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.community.announcement-readers.failed"))
    }

    async fn followers(&self, user_id: Uuid) -> DomainResult<Vec<Uuid>> {
        sqlx::query_scalar(
            "SELECT user_id FROM neighbor_ties WHERE other_id = $1 AND kind = 'follow' \
             AND EXISTS (SELECT FROM household_members \
               JOIN households ON households.id = household_id \
               WHERE household_members.user_id = neighbor_ties.user_id AND archived_at IS NULL)",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.community.followers.failed"))
    }

    async fn insert_post(&self, post: &Post, notifications: &[Notification]) -> DomainResult<()> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            sqlx::query(
                "INSERT INTO posts (created_at, id, author_id, announcement, title, body) \
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(post.created_at.to_sqlx())
            .bind(post.id)
            .bind(post.author_id)
            .bind(post.announcement)
            .bind(&post.title)
            .bind(&post.body)
            .execute(&mut *transaction)
            .await?;
            insert_notifications(&mut transaction, notifications).await?;
            transaction.commit().await
        };
        save.await
            .map_err(internal("database.community.insert-post.failed"))
    }

    async fn posts(
        &self,
        viewer: Uuid,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Post>> {
        let (limit, offset) = window(page);
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT * {VISIBLE_POSTS} ORDER BY id DESC LIMIT $3 OFFSET $4"
        )))
        .bind(viewer)
        .bind(query)
        .bind(limit)
        .bind(offset)
        .try_map(|row| post(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) {VISIBLE_POSTS}"
        )))
        .bind(viewer)
        .bind(query)
        .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.community.posts.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn post(&self, id: Uuid) -> DomainResult<Option<Post>> {
        sqlx::query("SELECT * FROM posts WHERE id = $1")
            .bind(id)
            .try_map(|row| post(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.community.post.failed"))
    }

    async fn delete_post(&self, id: Uuid) -> DomainResult<()> {
        let delete = async {
            let mut transaction = self.pool.begin().await?;
            sqlx::query("DELETE FROM notifications WHERE subject_id = $1")
                .bind(id)
                .execute(&mut *transaction)
                .await?;
            sqlx::query("DELETE FROM posts WHERE id = $1")
                .bind(id)
                .execute(&mut *transaction)
                .await?;
            transaction.commit().await
        };
        delete
            .await
            .map_err(internal("database.community.delete-post.failed"))
    }
}
