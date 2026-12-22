use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    DomainResult, Notification, NotificationKind, NotificationRepository, PaginatedResult,
    PaginationOptions,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{Columns, count, internal, window};
use crate::types::DbPool;

#[derive(Clone, Debug)]
pub struct SqlxNotificationRepository {
    pool: DbPool,
}

impl SqlxNotificationRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn notification(row: &PgRow) -> sqlx::Result<Notification> {
    Ok(Notification {
        id: row.try_get("id")?,
        user_id: row.try_get("user_id")?,
        kind: row.label("kind", NotificationKind::parse)?,
        subject_id: row.try_get("subject_id")?,
        created_at: row.time("created_at")?,
        read_at: row.optional_time("read_at")?,
    })
}

#[async_trait]
impl NotificationRepository for SqlxNotificationRepository {
    async fn list(
        &self,
        user_id: Uuid,
        unread: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Notification>> {
        let (limit, offset) = window(page);
        let rows = sqlx::query(
            "SELECT * FROM notifications WHERE user_id = $1 AND (NOT $2 OR read_at IS NULL) \
             ORDER BY id DESC LIMIT $3 OFFSET $4",
        )
        .bind(user_id)
        .bind(unread)
        .bind(limit)
        .bind(offset)
        .try_map(|row| notification(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(
            "SELECT count(*) FROM notifications \
             WHERE user_id = $1 AND (NOT $2 OR read_at IS NULL)",
        )
        .bind(user_id)
        .bind(unread)
        .fetch_one(&self.pool);
        let (items, total) = tokio::try_join!(rows, total)
            .map_err(internal("database.notifications.list.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn read(&self, user_id: Uuid, ids: Option<&[Uuid]>, now: Timestamp) -> DomainResult<()> {
        sqlx::query(
            "UPDATE notifications SET read_at = $3 WHERE user_id = $1 AND read_at IS NULL \
             AND ($2::uuid[] IS NULL OR id = ANY ($2))",
        )
        .bind(user_id)
        .bind(ids)
        .bind(now.to_sqlx())
        .execute(&self.pool)
        .await
        .map_err(internal("database.notifications.read.failed"))?;
        Ok(())
    }

    async fn purge(&self, before: Timestamp) -> DomainResult<u64> {
        let purged = sqlx::query("DELETE FROM notifications WHERE created_at < $1")
            .bind(before.to_sqlx())
            .execute(&self.pool)
            .await
            .map_err(internal("database.notifications.purge.failed"))?;
        Ok(purged.rows_affected())
    }
}
