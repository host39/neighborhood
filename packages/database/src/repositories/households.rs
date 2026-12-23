use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    DomainError, DomainResult, Home, Household, HouseholdChange, HouseholdRepository, Member,
    Membership, PaginatedResult, PaginationOptions, Relation,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{Columns, count, internal, orphaned, violates, window};
use crate::types::DbPool;

const LABEL_INDEX: &str = "households_label_idx";

#[derive(Clone, Debug)]
pub struct SqlxHouseholdRepository {
    pool: DbPool,
}

impl SqlxHouseholdRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

pub fn household(row: &PgRow) -> sqlx::Result<Household> {
    Ok(Household {
        id: row.try_get("id")?,
        label: row.try_get("label")?,
        area: row.unsigned("area")?,
        created_at: row.time("created_at")?,
        archived_at: row.optional_time("archived_at")?,
    })
}

fn membership(row: &PgRow) -> sqlx::Result<Membership> {
    Ok(Membership {
        relation: row.label("relation", Relation::parse)?,
        absent: row.try_get("absent")?,
    })
}

#[async_trait]
impl HouseholdRepository for SqlxHouseholdRepository {
    async fn get(&self, id: Uuid) -> DomainResult<Option<Household>> {
        sqlx::query("SELECT * FROM households WHERE id = $1")
            .bind(id)
            .try_map(|row| household(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.households.get.failed"))
    }

    async fn list(
        &self,
        archived: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Household>> {
        let (limit, offset) = window(page);
        let rows = sqlx::query(
            "SELECT * FROM households WHERE $1 OR archived_at IS NULL \
             ORDER BY lower(label), id LIMIT $2 OFFSET $3",
        )
        .bind(archived)
        .bind(limit)
        .bind(offset)
        .try_map(|row| household(&row))
        .fetch_all(&self.pool);
        let total =
            sqlx::query_scalar("SELECT count(*) FROM households WHERE $1 OR archived_at IS NULL")
                .bind(archived)
                .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.households.list.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn registry(&self) -> DomainResult<Vec<(Household, Vec<Uuid>)>> {
        sqlx::query(
            "SELECT households.*, ARRAY( \
               SELECT user_id FROM household_members WHERE household_id = households.id \
               ORDER BY since, user_id \
             ) AS members FROM households WHERE archived_at IS NULL ORDER BY lower(label), id",
        )
        .try_map(|row| Ok((household(&row)?, row.try_get("members")?)))
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.households.registry.failed"))
    }

    async fn insert(&self, household: &Household) -> DomainResult<bool> {
        let inserted = sqlx::query(
            "INSERT INTO households (created_at, area, id, label) VALUES ($1, $2, $3, $4) \
             ON CONFLICT ((lower(label))) DO NOTHING",
        )
        .bind(household.created_at.to_sqlx())
        .bind(i64::from(household.area))
        .bind(household.id)
        .bind(&household.label)
        .execute(&self.pool)
        .await
        .map_err(internal("database.households.insert.failed"))?;
        Ok(inserted.rows_affected() == 1)
    }

    async fn update(
        &self,
        id: Uuid,
        change: &HouseholdChange,
        now: Timestamp,
    ) -> DomainResult<Option<Household>> {
        sqlx::query(
            "UPDATE households SET label = coalesce($2, label), area = coalesce($3, area), \
             archived_at = CASE WHEN $4 THEN coalesce(archived_at, $5) \
               WHEN NOT $4 THEN NULL ELSE archived_at END \
             WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(&change.label)
        .bind(change.area.map(i64::from))
        .bind(change.archived)
        .bind(now.to_sqlx())
        .try_map(|row| household(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            if violates(&error, LABEL_INDEX) {
                DomainError::business_rule("Another household has this label.", "LABEL_TAKEN")
            } else {
                DomainError::internal("database.households.update.failed", error)
            }
        })
    }

    async fn members(&self, id: Uuid) -> DomainResult<Vec<Member>> {
        sqlx::query(
            "SELECT * FROM household_members WHERE household_id = $1 \
             ORDER BY since, user_id",
        )
        .bind(id)
        .try_map(|row: PgRow| {
            Ok(Member {
                user_id: row.try_get("user_id")?,
                membership: membership(&row)?,
                since: row.time("since")?,
                name: None,
            })
        })
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.households.members.failed"))
    }

    async fn save_member(
        &self,
        id: Uuid,
        user_id: Uuid,
        membership: Membership,
        now: Timestamp,
    ) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO household_members (since, household_id, user_id, absent, relation) \
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT (household_id, user_id) \
             DO UPDATE SET absent = excluded.absent, relation = excluded.relation",
        )
        .bind(now.to_sqlx())
        .bind(id)
        .bind(user_id)
        .bind(membership.absent)
        .bind(membership.relation.as_str())
        .execute(&self.pool)
        .await
        .map_err(|error| {
            if orphaned(&error) {
                DomainError::not_found("User", user_id.to_string())
            } else {
                DomainError::internal("database.households.save-member.failed", error)
            }
        })?;
        Ok(())
    }

    async fn remove_member(&self, id: Uuid, user_id: Uuid) -> DomainResult<bool> {
        let removed =
            sqlx::query("DELETE FROM household_members WHERE household_id = $1 AND user_id = $2")
                .bind(id)
                .bind(user_id)
                .execute(&self.pool)
                .await
                .map_err(internal("database.households.remove-member.failed"))?;
        Ok(removed.rows_affected() == 1)
    }

    async fn homes(&self, user_id: Uuid) -> DomainResult<Vec<Home>> {
        sqlx::query(
            "SELECT households.*, since, relation, absent FROM household_members \
             JOIN households ON households.id = household_id \
             WHERE user_id = $1 AND archived_at IS NULL ORDER BY lower(label)",
        )
        .bind(user_id)
        .try_map(|row| {
            Ok(Home {
                household: household(&row)?,
                membership: membership(&row)?,
                since: row.time("since")?,
            })
        })
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.households.homes.failed"))
    }
}
