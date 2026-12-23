use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    DomainError, DomainResult, Gate, GateChange, GateDeskRepository, GateRules, WatchEntry,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{Columns, internal, violates};
use crate::types::DbPool;

const NAME_INDEX: &str = "gates_name_idx";

#[derive(Clone, Debug)]
pub struct SqlxGateDeskRepository {
    pool: DbPool,
}

impl SqlxGateDeskRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn gate(row: &PgRow) -> sqlx::Result<Gate> {
    Ok(Gate {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        created_at: row.time("created_at")?,
        closed_at: row.optional_time("closed_at")?,
    })
}

#[async_trait]
impl GateDeskRepository for SqlxGateDeskRepository {
    async fn gates(&self) -> DomainResult<Vec<Gate>> {
        sqlx::query("SELECT * FROM gates ORDER BY lower(name)")
            .try_map(|row| gate(&row))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.gate-desk.gates.failed"))
    }

    async fn insert_gate(&self, gate: &Gate) -> DomainResult<bool> {
        let inserted = sqlx::query(
            "INSERT INTO gates (created_at, id, name) VALUES ($1, $2, $3) \
             ON CONFLICT ((lower(name))) DO NOTHING",
        )
        .bind(gate.created_at.to_sqlx())
        .bind(gate.id)
        .bind(&gate.name)
        .execute(&self.pool)
        .await
        .map_err(internal("database.gate-desk.insert-gate.failed"))?;
        Ok(inserted.rows_affected() == 1)
    }

    async fn update_gate(
        &self,
        id: Uuid,
        change: &GateChange,
        now: Timestamp,
    ) -> DomainResult<Option<Gate>> {
        sqlx::query(
            "UPDATE gates SET name = coalesce($2, name), \
             closed_at = CASE WHEN $3 THEN coalesce(closed_at, $4) \
               WHEN NOT $3 THEN NULL ELSE closed_at END \
             WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(&change.name)
        .bind(change.closed)
        .bind(now.to_sqlx())
        .try_map(|row| gate(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            if violates(&error, NAME_INDEX) {
                DomainError::business_rule("Another gate has this name.", "GATE_NAME_TAKEN")
            } else {
                DomainError::internal("database.gate-desk.update-gate.failed", error)
            }
        })
    }

    async fn rules(&self) -> DomainResult<GateRules> {
        let found = sqlx::query("SELECT * FROM gate_rules")
            .try_map(|row: PgRow| {
                Ok(GateRules {
                    call_after: row.unsigned("call_after")?,
                    ask_absent_owners: row.try_get("ask_absent_owners")?,
                    leave_at_gate: row.try_get("leave_at_gate")?,
                })
            })
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.gate-desk.rules.failed"))?;
        Ok(found.unwrap_or_default())
    }

    async fn save_rules(&self, rules: &GateRules) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO gate_rules (call_after, ask_absent_owners, leave_at_gate) \
             VALUES ($1, $2, $3) ON CONFLICT (singleton) DO UPDATE \
             SET call_after = excluded.call_after, leave_at_gate = excluded.leave_at_gate, \
               ask_absent_owners = excluded.ask_absent_owners",
        )
        .bind(i32::from(rules.call_after))
        .bind(rules.ask_absent_owners)
        .bind(rules.leave_at_gate)
        .execute(&self.pool)
        .await
        .map_err(internal("database.gate-desk.save-rules.failed"))?;
        Ok(())
    }

    async fn watch_list(&self) -> DomainResult<Vec<WatchEntry>> {
        sqlx::query("SELECT * FROM watch_list ORDER BY id DESC")
            .try_map(|row: PgRow| {
                Ok(WatchEntry {
                    id: row.try_get("id")?,
                    name: row.try_get("name")?,
                    phone: row.try_get("phone")?,
                    reason: row.try_get("reason")?,
                    added_by: row.try_get("added_by")?,
                    created_at: row.time("created_at")?,
                })
            })
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.gate-desk.watch-list.failed"))
    }

    async fn insert_watch(&self, entry: &WatchEntry) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO watch_list (created_at, id, added_by, name, phone, reason) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(entry.created_at.to_sqlx())
        .bind(entry.id)
        .bind(entry.added_by)
        .bind(&entry.name)
        .bind(&entry.phone)
        .bind(&entry.reason)
        .execute(&self.pool)
        .await
        .map_err(internal("database.gate-desk.insert-watch.failed"))?;
        Ok(())
    }

    async fn remove_watch(&self, id: Uuid) -> DomainResult<bool> {
        let removed = sqlx::query("DELETE FROM watch_list WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(internal("database.gate-desk.remove-watch.failed"))?;
        Ok(removed.rows_affected() == 1)
    }
}
