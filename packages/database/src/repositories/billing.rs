use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    Bill, BillFilter, BillingRepository, DomainResult, Household, Month, Notification,
    PaginatedResult, PaginationOptions, Rate,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::households::household;
use crate::repositories::shared::{Columns, count, insert_notifications, internal, window};
use crate::types::DbPool;

#[derive(Clone, Debug)]
pub struct SqlxBillingRepository {
    pool: DbPool,
}

impl SqlxBillingRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn rate(row: &PgRow) -> sqlx::Result<Rate> {
    Ok(Rate {
        month: Month::containing(row.date("month")?),
        price: row.unsigned("price")?,
        currency: row.try_get("currency")?,
    })
}

fn bill(row: &PgRow) -> sqlx::Result<Bill> {
    Ok(Bill {
        id: row.try_get("id")?,
        household_id: row.try_get("household_id")?,
        household_label: row.try_get("label")?,
        month: Month::containing(row.date("month")?),
        area: row.unsigned("area")?,
        price: row.unsigned("price")?,
        currency: row.try_get("currency")?,
        amount: row.unsigned("amount")?,
        issued_at: row.time("issued_at")?,
        voided_at: row.optional_time("voided_at")?,
        void_reason: row.try_get("void_reason")?,
    })
}

#[async_trait]
impl BillingRepository for SqlxBillingRepository {
    async fn rates(&self) -> DomainResult<Vec<Rate>> {
        sqlx::query("SELECT * FROM maintenance_rates ORDER BY month DESC")
            .try_map(|row| rate(&row))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.billing.rates.failed"))
    }

    async fn rate(&self, month: Month) -> DomainResult<Option<Rate>> {
        sqlx::query("SELECT * FROM maintenance_rates WHERE month <= $1 ORDER BY month DESC LIMIT 1")
            .bind(month.first_day().to_sqlx())
            .try_map(|row| rate(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.billing.rate.failed"))
    }

    async fn save_rate(&self, rate: &Rate) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO maintenance_rates (price, month, currency) VALUES ($1, $2, $3) \
             ON CONFLICT (month) DO UPDATE \
             SET price = excluded.price, currency = excluded.currency",
        )
        .bind(i64::from(rate.price))
        .bind(rate.month.first_day().to_sqlx())
        .bind(&rate.currency)
        .execute(&self.pool)
        .await
        .map_err(internal("database.billing.save-rate.failed"))?;
        Ok(())
    }

    async fn unbilled(&self, month: Month) -> DomainResult<Vec<(Household, Vec<Uuid>)>> {
        sqlx::query(
            "SELECT households.*, ARRAY( \
               SELECT user_id FROM household_members WHERE household_id = households.id \
             ) AS members FROM households \
             WHERE archived_at IS NULL AND NOT EXISTS ( \
               SELECT FROM bills \
               WHERE household_id = households.id AND month = $1 AND voided_at IS NULL \
             ) ORDER BY lower(label)",
        )
        .bind(month.first_day().to_sqlx())
        .try_map(|row| Ok((household(&row)?, row.try_get("members")?)))
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.billing.unbilled.failed"))
    }

    async fn issue(
        &self,
        bills: &[Bill],
        notifications: &[Notification],
    ) -> DomainResult<Vec<Uuid>> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            let mut saved = Vec::with_capacity(bills.len());
            for bill in bills {
                let inserted: Option<Uuid> = sqlx::query_scalar(
                    "INSERT INTO bills \
                     (issued_at, amount, month, area, price, id, household_id, currency) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
                     ON CONFLICT (household_id, month) WHERE voided_at IS NULL DO NOTHING \
                     RETURNING id",
                )
                .bind(bill.issued_at.to_sqlx())
                .bind(
                    i64::try_from(bill.amount)
                        .map_err(|error| sqlx::Error::Encode(error.into()))?,
                )
                .bind(bill.month.first_day().to_sqlx())
                .bind(i64::from(bill.area))
                .bind(i64::from(bill.price))
                .bind(bill.id)
                .bind(bill.household_id)
                .bind(&bill.currency)
                .fetch_optional(&mut *transaction)
                .await?;
                saved.extend(inserted);
            }
            let announced: Vec<Notification> = notifications
                .iter()
                .filter(|notification| saved.contains(&notification.subject_id))
                .cloned()
                .collect();
            insert_notifications(&mut transaction, &announced).await?;
            transaction.commit().await?;
            Ok(saved)
        };
        save.await
            .map_err(internal("database.billing.issue.failed"))
    }

    async fn list(
        &self,
        filter: &BillFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Bill>> {
        let (limit, offset) = window(page);
        let month = filter.month.map(|month| month.first_day().to_sqlx());
        let rows = sqlx::query(
            "SELECT bills.*, label FROM bills JOIN households ON households.id = household_id \
             WHERE ($1::uuid[] IS NULL OR household_id = ANY ($1)) \
               AND ($2::date IS NULL OR month = $2) \
             ORDER BY month DESC, lower(label), bills.id DESC LIMIT $3 OFFSET $4",
        )
        .bind(&filter.households)
        .bind(month)
        .bind(limit)
        .bind(offset)
        .try_map(|row| bill(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(
            "SELECT count(*) FROM bills WHERE ($1::uuid[] IS NULL OR household_id = ANY ($1)) \
             AND ($2::date IS NULL OR month = $2)",
        )
        .bind(&filter.households)
        .bind(month)
        .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.billing.list.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn get(&self, id: Uuid) -> DomainResult<Option<Bill>> {
        sqlx::query(
            "SELECT bills.*, label FROM bills JOIN households ON households.id = household_id \
             WHERE bills.id = $1",
        )
        .bind(id)
        .try_map(|row| bill(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.billing.get.failed"))
    }

    async fn void(&self, id: Uuid, reason: &str, now: Timestamp) -> DomainResult<bool> {
        let voided = sqlx::query(
            "UPDATE bills SET voided_at = $2, void_reason = $3 WHERE id = $1 AND voided_at IS NULL",
        )
        .bind(id)
        .bind(now.to_sqlx())
        .bind(reason)
        .execute(&self.pool)
        .await
        .map_err(internal("database.billing.void.failed"))?;
        Ok(voided.rows_affected() == 1)
    }
}
