use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{DomainError, DomainResult, Duty, TeamRepository};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{Columns, internal, orphaned};
use crate::types::DbPool;

#[derive(Clone, Debug)]
pub struct SqlxTeamRepository {
    pool: DbPool,
}

impl SqlxTeamRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TeamRepository for SqlxTeamRepository {
    async fn duties(&self, ids: &[Uuid]) -> DomainResult<Vec<(Uuid, Duty)>> {
        sqlx::query("SELECT user_id, duty FROM duties WHERE user_id = ANY ($1)")
            .bind(ids)
            .try_map(|row: PgRow| Ok((row.try_get("user_id")?, row.label("duty", Duty::parse)?)))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.team.duties.failed"))
    }

    async fn assign(&self, user_id: Uuid, duty: Option<Duty>, now: Timestamp) -> DomainResult<()> {
        let save = async {
            let Some(duty) = duty else {
                let mut transaction = self.pool.begin().await?;
                sqlx::query("DELETE FROM duties WHERE user_id = $1")
                    .bind(user_id)
                    .execute(&mut *transaction)
                    .await?;
                sqlx::query("UPDATE tickets SET assignee_id = NULL WHERE assignee_id = $1")
                    .bind(user_id)
                    .execute(&mut *transaction)
                    .await?;
                return transaction.commit().await;
            };
            sqlx::query(
                "INSERT INTO duties (since, user_id, duty) VALUES ($1, $2, $3) \
                 ON CONFLICT (user_id) DO UPDATE SET since = excluded.since, duty = excluded.duty",
            )
            .bind(now.to_sqlx())
            .bind(user_id)
            .bind(duty.as_str())
            .execute(&self.pool)
            .await?;
            Ok(())
        };
        save.await.map_err(|error| {
            if orphaned(&error) {
                DomainError::not_found("User", user_id.to_string())
            } else {
                DomainError::internal("database.team.assign.failed", error)
            }
        })
    }

    async fn everybody(&self) -> DomainResult<Vec<Uuid>> {
        sqlx::query_scalar("SELECT id FROM auth.users")
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.team.everybody.failed"))
    }
}
