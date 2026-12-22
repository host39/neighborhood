use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{DomainResult, PushRepository, PushSubscription};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{Columns, internal, unreadable};
use crate::types::DbPool;

#[derive(Clone, Debug)]
pub struct SqlxPushRepository {
    pool: DbPool,
}

impl SqlxPushRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn bytes<const N: usize>(row: &PgRow, name: &str) -> sqlx::Result<[u8; N]> {
    row.try_get::<&[u8], _>(name)?
        .try_into()
        .map_err(|_| unreadable(name))
}

fn subscription(row: &PgRow) -> sqlx::Result<PushSubscription> {
    Ok(PushSubscription {
        id: row.try_get("id")?,
        user_id: row.try_get("user_id")?,
        endpoint: row.try_get("endpoint")?,
        public_key: bytes(row, "public_key")?,
        secret: bytes(row, "secret")?,
        registered_at: row.time("registered_at")?,
    })
}

#[async_trait]
impl PushRepository for SqlxPushRepository {
    async fn register(&self, subscription: &PushSubscription, limit: u32) -> DomainResult<()> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            sqlx::query(
                "INSERT INTO push_subscriptions \
                 (registered_at, id, user_id, endpoint, public_key, secret) \
                 VALUES ($1, $2, $3, $4, $5, $6) \
                 ON CONFLICT (endpoint) DO UPDATE SET registered_at = excluded.registered_at, \
                   id = excluded.id, user_id = excluded.user_id, \
                   public_key = excluded.public_key, secret = excluded.secret",
            )
            .bind(subscription.registered_at.to_sqlx())
            .bind(subscription.id)
            .bind(subscription.user_id)
            .bind(&subscription.endpoint)
            .bind(&subscription.public_key[..])
            .bind(&subscription.secret[..])
            .execute(&mut *transaction)
            .await?;
            sqlx::query(
                "DELETE FROM push_subscriptions WHERE id IN ( \
                   SELECT id FROM push_subscriptions WHERE user_id = $1 \
                   ORDER BY registered_at DESC, id DESC OFFSET $2)",
            )
            .bind(subscription.user_id)
            .bind(i64::from(limit))
            .execute(&mut *transaction)
            .await?;
            transaction.commit().await
        };
        save.await
            .map_err(internal("database.push.register.failed"))
    }

    async fn forget(&self, user_id: Uuid, endpoint: Option<&str>) -> DomainResult<()> {
        sqlx::query(
            "DELETE FROM push_subscriptions \
             WHERE user_id = $1 AND ($2::text IS NULL OR endpoint = $2)",
        )
        .bind(user_id)
        .bind(endpoint)
        .execute(&self.pool)
        .await
        .map_err(internal("database.push.forget.failed"))?;
        Ok(())
    }

    async fn remove(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM push_subscriptions WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(internal("database.push.remove.failed"))?;
        Ok(())
    }

    async fn subscriptions(&self, users: &[Uuid]) -> DomainResult<Vec<PushSubscription>> {
        sqlx::query("SELECT * FROM push_subscriptions WHERE user_id = ANY ($1)")
            .bind(users)
            .try_map(|row| subscription(&row))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.push.subscriptions.failed"))
    }

    async fn claim(
        &self,
        since: Timestamp,
        now: Timestamp,
    ) -> DomainResult<Vec<(Uuid, Timestamp)>> {
        // The row lock lets one of two servers have a row; the other then sees `pushed_at`.
        sqlx::query(
            "UPDATE notifications SET pushed_at = $2 \
             WHERE kind = 'visitor_request' AND created_at > $1 \
               AND pushed_at IS NULL AND read_at IS NULL \
               AND EXISTS (SELECT FROM visitor_requests \
                 WHERE visitor_requests.id = subject_id AND approved IS NULL) \
             RETURNING user_id, created_at",
        )
        .bind(since.to_sqlx())
        .bind(now.to_sqlx())
        .try_map(|row: PgRow| Ok((row.try_get("user_id")?, row.time("created_at")?)))
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.push.claim.failed"))
    }

    async fn purge(&self, before: Timestamp) -> DomainResult<u64> {
        let purged = sqlx::query("DELETE FROM push_subscriptions WHERE registered_at < $1")
            .bind(before.to_sqlx())
            .execute(&self.pool)
            .await
            .map_err(internal("database.push.purge.failed"))?;
        Ok(purged.rows_affected())
    }
}
