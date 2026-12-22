use async_trait::async_trait;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    DomainResult, Notification, PaginatedResult, PaginationOptions, Ticket, TicketFilter,
    TicketRepository, TicketStatus, TicketUpdate,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{
    Columns, count, insert_notifications, internal, unreadable, window,
};
use crate::types::DbPool;

#[derive(Clone, Debug)]
pub struct SqlxTicketRepository {
    pool: DbPool,
}

impl SqlxTicketRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn ticket(row: &PgRow) -> sqlx::Result<Ticket> {
    Ok(Ticket {
        id: row.try_get("id")?,
        household_id: row.try_get("household_id")?,
        household_label: row.try_get("label")?,
        author_id: row.try_get("author_id")?,
        title: row.try_get("title")?,
        body: row.try_get("body")?,
        status: row.label("status", TicketStatus::parse)?,
        created_at: row.time("created_at")?,
        updated_at: row.time("updated_at")?,
    })
}

fn update(row: &PgRow) -> sqlx::Result<TicketUpdate> {
    let status: Option<&str> = row.try_get("status")?;
    Ok(TicketUpdate {
        id: row.try_get("id")?,
        ticket_id: row.try_get("ticket_id")?,
        author_id: row.try_get("author_id")?,
        administrator: row.try_get("administrator")?,
        status: status
            .map(|status| TicketStatus::parse(status).ok_or_else(|| unreadable("status")))
            .transpose()?,
        body: row.try_get("body")?,
        created_at: row.time("created_at")?,
    })
}

#[async_trait]
impl TicketRepository for SqlxTicketRepository {
    async fn list(
        &self,
        filter: &TicketFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Ticket>> {
        let (limit, offset) = window(page);
        let status = filter.status.map(TicketStatus::as_str);
        let rows = sqlx::query(
            "SELECT tickets.*, label FROM tickets \
             JOIN households ON households.id = household_id \
             WHERE ($1::uuid IS NULL OR author_id = $1) AND ($2::text IS NULL OR status = $2) \
             ORDER BY updated_at DESC, tickets.id LIMIT $3 OFFSET $4",
        )
        .bind(filter.author_id)
        .bind(status)
        .bind(limit)
        .bind(offset)
        .try_map(|row| ticket(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(
            "SELECT count(*) FROM tickets \
             WHERE ($1::uuid IS NULL OR author_id = $1) AND ($2::text IS NULL OR status = $2)",
        )
        .bind(filter.author_id)
        .bind(status)
        .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.tickets.list.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn get(&self, id: Uuid) -> DomainResult<Option<Ticket>> {
        sqlx::query(
            "SELECT tickets.*, label FROM tickets \
             JOIN households ON households.id = household_id WHERE tickets.id = $1",
        )
        .bind(id)
        .try_map(|row| ticket(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.tickets.get.failed"))
    }

    async fn updates(&self, ticket_id: Uuid) -> DomainResult<Vec<TicketUpdate>> {
        sqlx::query("SELECT * FROM ticket_updates WHERE ticket_id = $1 ORDER BY id")
            .bind(ticket_id)
            .try_map(|row| update(&row))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.tickets.updates.failed"))
    }

    async fn watchers(&self) -> DomainResult<Vec<Uuid>> {
        sqlx::query_scalar(
            "SELECT users.id FROM auth.users \
             LEFT JOIN contact_settings ON contact_settings.user_id = users.id \
             WHERE coalesce(tickets, true)",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.tickets.watchers.failed"))
    }

    async fn insert(&self, ticket: &Ticket, notifications: &[Notification]) -> DomainResult<()> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            sqlx::query(
                "INSERT INTO tickets \
                 (created_at, updated_at, id, household_id, author_id, title, body, status) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(ticket.created_at.to_sqlx())
            .bind(ticket.updated_at.to_sqlx())
            .bind(ticket.id)
            .bind(ticket.household_id)
            .bind(ticket.author_id)
            .bind(&ticket.title)
            .bind(&ticket.body)
            .bind(ticket.status.as_str())
            .execute(&mut *transaction)
            .await?;
            insert_notifications(&mut transaction, notifications).await?;
            transaction.commit().await
        };
        save.await
            .map_err(internal("database.tickets.insert.failed"))
    }

    async fn update(
        &self,
        update: &TicketUpdate,
        expected: TicketStatus,
        notifications: &[Notification],
    ) -> DomainResult<bool> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            let moved = sqlx::query(
                "UPDATE tickets SET status = coalesce($3, status), updated_at = $4 \
                 WHERE id = $1 AND status = $2",
            )
            .bind(update.ticket_id)
            .bind(expected.as_str())
            .bind(update.status.map(TicketStatus::as_str))
            .bind(update.created_at.to_sqlx())
            .execute(&mut *transaction)
            .await?;
            if moved.rows_affected() == 0 {
                return Ok(false);
            }
            sqlx::query(
                "INSERT INTO ticket_updates \
                 (created_at, id, ticket_id, author_id, administrator, status, body) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(update.created_at.to_sqlx())
            .bind(update.id)
            .bind(update.ticket_id)
            .bind(update.author_id)
            .bind(update.administrator)
            .bind(update.status.map(TicketStatus::as_str))
            .bind(&update.body)
            .execute(&mut *transaction)
            .await?;
            insert_notifications(&mut transaction, notifications).await?;
            transaction.commit().await?;
            Ok(true)
        };
        save.await
            .map_err(internal("database.tickets.update.failed"))
    }
}
