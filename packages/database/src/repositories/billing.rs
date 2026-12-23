use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    Bill, BillFilter, BillLine, BillingRepository, BillingSummary, ChargeBasis, DomainResult,
    ExtraCharge, HomeStanding, Household, Month, Notification, NotificationKind, PaginatedResult,
    PaginationOptions, Payment, PaymentMethod, Rate, Standing, Terms, notify,
};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::repositories::households::household;
use crate::repositories::shared::{
    Columns, count, insert_notifications, internal, unreadable, window,
};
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

fn charge(row: &PgRow) -> sqlx::Result<ExtraCharge> {
    Ok(ExtraCharge {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        basis: row.label("basis", ChargeBasis::parse)?,
        price: row.unsigned("price")?,
    })
}

fn lines(row: &PgRow) -> sqlx::Result<Vec<BillLine>> {
    let names: Vec<String> = row.try_get("charge_names")?;
    let amounts: Vec<i64> = row.try_get("charge_amounts")?;
    names
        .into_iter()
        .zip(amounts)
        .map(|(name, amount)| {
            let amount = u64::try_from(amount).map_err(|_| unreadable("charge_amounts"))?;
            Ok(BillLine { name, amount })
        })
        .collect()
}

fn payment(row: &PgRow) -> sqlx::Result<Option<Payment>> {
    let Some(recorded_at) = row.optional_time("paid_at")? else {
        return Ok(None);
    };
    Ok(Some(Payment {
        paid_on: row.date("paid_on")?,
        method: row.label("payment_method", PaymentMethod::parse)?,
        late_fee: row.unsigned("paid_fee")?,
        recorded_at,
    }))
}

/// Money as Postgres stores it.
fn money(amount: u64) -> sqlx::Result<i64> {
    i64::try_from(amount).map_err(|error| sqlx::Error::Encode(error.into()))
}

/// Tells the members of the bills' households. `false` when there is nobody to tell.
async fn tell(connection: &mut PgConnection, bills: &[Uuid], now: Timestamp) -> sqlx::Result<bool> {
    let members: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT bills.id, user_id FROM bills \
         JOIN household_members ON household_members.household_id = bills.household_id \
         WHERE bills.id = ANY ($1)",
    )
    .bind(bills)
    .fetch_all(&mut *connection)
    .await?;
    let notifications: Vec<Notification> = members
        .into_iter()
        .flat_map(|(bill, user)| notify([user], NotificationKind::BillReminder, bill, now))
        .collect();
    insert_notifications(connection, &notifications).await?;
    Ok(!notifications.is_empty())
}

/// The condition for [`list_bounds`] bound as `$1` to `$5`.
const LISTED: &str = "($1::uuid[] IS NULL OR household_id = ANY ($1)) \
     AND ($2::date IS NULL OR month = $2) \
     AND (NOT $3 OR (paid_at IS NULL AND voided_at IS NULL)) \
     AND ($4::date IS NULL OR due_on < $4) \
     AND (NOT $5 OR paid_at IS NOT NULL)";

/// Whether only unpaid bills are listed, the day they must be due before, and whether only paid
/// ones are.
fn list_bounds(standing: Option<Standing>) -> (bool, Option<jiff_sqlx::Date>, bool) {
    match standing {
        None => (false, None, false),
        Some(Standing::Unpaid) => (true, None, false),
        Some(Standing::Overdue(today)) => (true, Some(today.to_sqlx()), false),
        Some(Standing::Paid) => (false, None, true),
    }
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
        charges: lines(row)?,
        amount: row.unsigned("amount")?,
        due_on: row.date("due_on")?,
        late_fee: row.unsigned("late_fee")?,
        issued_at: row.time("issued_at")?,
        reminded_at: row.optional_time("reminded_at")?,
        payment: payment(row)?,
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

    async fn terms(&self) -> DomainResult<Terms> {
        let found = sqlx::query("SELECT * FROM billing_terms")
            .try_map(|row: PgRow| {
                Ok(Terms {
                    due_day: row.unsigned("due_day")?,
                    late_fee: row.unsigned("late_fee")?,
                    reminder_days: row.unsigned("reminder_days")?,
                })
            })
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.billing.terms.failed"))?;
        Ok(found.unwrap_or_default())
    }

    async fn save_terms(&self, terms: &Terms) -> DomainResult<()> {
        const FAILED: &str = "database.billing.save-terms.failed";
        sqlx::query(
            "INSERT INTO billing_terms (late_fee, due_day, reminder_days) VALUES ($1, $2, $3) \
             ON CONFLICT (singleton) DO UPDATE SET late_fee = excluded.late_fee, \
               due_day = excluded.due_day, reminder_days = excluded.reminder_days",
        )
        .bind(money(terms.late_fee).map_err(internal(FAILED))?)
        .bind(i32::from(terms.due_day))
        .bind(i32::from(terms.reminder_days))
        .execute(&self.pool)
        .await
        .map_err(internal(FAILED))?;
        Ok(())
    }

    async fn charges(&self) -> DomainResult<Vec<ExtraCharge>> {
        sqlx::query("SELECT * FROM extra_charges ORDER BY id")
            .try_map(|row| charge(&row))
            .fetch_all(&self.pool)
            .await
            .map_err(internal("database.billing.charges.failed"))
    }

    async fn insert_charge(&self, charge: &ExtraCharge) -> DomainResult<()> {
        sqlx::query("INSERT INTO extra_charges (price, id, name, basis) VALUES ($1, $2, $3, $4)")
            .bind(i64::from(charge.price))
            .bind(charge.id)
            .bind(&charge.name)
            .bind(charge.basis.as_str())
            .execute(&self.pool)
            .await
            .map_err(internal("database.billing.insert-charge.failed"))?;
        Ok(())
    }

    async fn update_charge(&self, charge: &ExtraCharge) -> DomainResult<bool> {
        let updated =
            sqlx::query("UPDATE extra_charges SET price = $1, name = $3, basis = $4 WHERE id = $2")
                .bind(i64::from(charge.price))
                .bind(charge.id)
                .bind(&charge.name)
                .bind(charge.basis.as_str())
                .execute(&self.pool)
                .await
                .map_err(internal("database.billing.update-charge.failed"))?;
        Ok(updated.rows_affected() == 1)
    }

    async fn delete_charge(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM extra_charges WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(internal("database.billing.delete-charge.failed"))?;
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
                let names: Vec<&str> = bill.charges.iter().map(|line| &*line.name).collect();
                let amounts = bill.charges.iter().map(|line| money(line.amount));
                let amounts = amounts.collect::<sqlx::Result<Vec<i64>>>()?;
                let inserted: Option<Uuid> = sqlx::query_scalar(
                    "INSERT INTO bills \
                     (issued_at, amount, month, area, price, id, household_id, currency, \
                      late_fee, due_on, charge_names, charge_amounts) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
                     ON CONFLICT (household_id, month) WHERE voided_at IS NULL DO NOTHING \
                     RETURNING id",
                )
                .bind(bill.issued_at.to_sqlx())
                .bind(money(bill.amount)?)
                .bind(bill.month.first_day().to_sqlx())
                .bind(i64::from(bill.area))
                .bind(i64::from(bill.price))
                .bind(bill.id)
                .bind(bill.household_id)
                .bind(&bill.currency)
                .bind(money(bill.late_fee)?)
                .bind(bill.due_on.to_sqlx())
                .bind(names)
                .bind(amounts)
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
        let (unpaid, due_before, paid) = list_bounds(filter.standing);
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT bills.*, label FROM bills JOIN households ON households.id = household_id \
             WHERE {LISTED} \
             ORDER BY month DESC, lower(label), bills.id DESC LIMIT $6 OFFSET $7"
        )))
        .bind(&filter.households)
        .bind(month)
        .bind(unpaid)
        .bind(due_before)
        .bind(paid)
        .bind(limit)
        .bind(offset)
        .try_map(|row| bill(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM bills WHERE {LISTED}"
        )))
        .bind(&filter.households)
        .bind(month)
        .bind(unpaid)
        .bind(due_before)
        .bind(paid)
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

    async fn summary(
        &self,
        month: Month,
        currency: &str,
        overdue_on: Date,
    ) -> DomainResult<BillingSummary> {
        sqlx::query(
            "SELECT \
               coalesce(sum(amount) FILTER (WHERE month = $1), 0)::bigint AS billed, \
               coalesce(sum(amount + paid_fee) FILTER (WHERE month = $1), 0)::bigint \
                 AS collected, \
               count(DISTINCT household_id) FILTER (WHERE paid_at IS NULL AND due_on < $3) \
                 AS overdue_homes, \
               coalesce(sum(amount + late_fee) \
                 FILTER (WHERE paid_at IS NULL AND due_on < $3), 0)::bigint AS overdue_amount \
             FROM bills WHERE voided_at IS NULL AND currency = $2 \
               AND (month = $1 OR paid_at IS NULL)",
        )
        .bind(month.first_day().to_sqlx())
        .bind(currency)
        .bind(overdue_on.to_sqlx())
        .try_map(|row: PgRow| {
            Ok(BillingSummary {
                currency: currency.to_owned(),
                billed: row.unsigned("billed")?,
                collected: row.unsigned("collected")?,
                overdue_homes: row.unsigned("overdue_homes")?,
                overdue_amount: row.unsigned("overdue_amount")?,
            })
        })
        .fetch_one(&self.pool)
        .await
        .map_err(internal("database.billing.summary.failed"))
    }

    async fn homes(
        &self,
        since: Option<Month>,
        currency: &str,
        today: Date,
    ) -> DomainResult<Vec<HomeStanding>> {
        sqlx::query(
            "SELECT household_id, label, \
               count(*) FILTER (WHERE ($1::date IS NULL OR month >= $1) \
                 AND (paid_on > due_on OR (paid_at IS NULL AND due_on < $2))) AS late, \
               count(*) FILTER (WHERE paid_at IS NULL AND due_on < $2) AS overdue, \
               coalesce(sum(amount + CASE WHEN due_on < $2 THEN late_fee ELSE 0 END) \
                 FILTER (WHERE paid_at IS NULL), 0)::bigint AS owed \
             FROM bills JOIN households ON households.id = household_id \
             WHERE voided_at IS NULL AND currency = $3 \
             GROUP BY household_id, label ORDER BY lower(label), household_id",
        )
        .bind(since.map(|month| month.first_day().to_sqlx()))
        .bind(today.to_sqlx())
        .bind(currency)
        .try_map(|row: PgRow| {
            Ok(HomeStanding {
                household_id: row.try_get("household_id")?,
                household_label: row.try_get("label")?,
                late: row.unsigned("late")?,
                overdue: row.unsigned("overdue")?,
                owed: row.unsigned("owed")?,
                currency: currency.to_owned(),
            })
        })
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.billing.homes.failed"))
    }

    async fn pay(&self, id: Uuid, payment: &Payment) -> DomainResult<bool> {
        const FAILED: &str = "database.billing.pay.failed";
        let paid = sqlx::query(
            "UPDATE bills SET paid_at = $2, paid_on = $3, paid_fee = $4, payment_method = $5 \
             WHERE id = $1 AND paid_at IS NULL AND voided_at IS NULL",
        )
        .bind(id)
        .bind(payment.recorded_at.to_sqlx())
        .bind(payment.paid_on.to_sqlx())
        .bind(money(payment.late_fee).map_err(internal(FAILED))?)
        .bind(payment.method.as_str())
        .execute(&self.pool)
        .await
        .map_err(internal(FAILED))?;
        Ok(paid.rows_affected() == 1)
    }

    async fn unpay(&self, id: Uuid) -> DomainResult<bool> {
        let taken_back = sqlx::query(
            "UPDATE bills SET paid_at = NULL, paid_on = NULL, paid_fee = NULL, \
               payment_method = NULL \
             WHERE id = $1 AND paid_at IS NOT NULL",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(internal("database.billing.unpay.failed"))?;
        Ok(taken_back.rows_affected() == 1)
    }

    async fn remind(&self, id: Uuid, since: Timestamp, now: Timestamp) -> DomainResult<bool> {
        let remind = async {
            let mut transaction = self.pool.begin().await?;
            let marked = sqlx::query(
                "UPDATE bills SET reminded_at = $3 \
                 WHERE id = $1 AND paid_at IS NULL AND voided_at IS NULL \
                   AND (reminded_at IS NULL OR reminded_at <= $2)",
            )
            .bind(id)
            .bind(since.to_sqlx())
            .bind(now.to_sqlx())
            .execute(&mut *transaction)
            .await?;
            if marked.rows_affected() == 0 || !tell(&mut transaction, &[id], now).await? {
                return Ok(false);
            }
            transaction.commit().await?;
            Ok(true)
        };
        remind
            .await
            .map_err(internal("database.billing.remind.failed"))
    }

    async fn remind_due(
        &self,
        today: Date,
        issued_before: Timestamp,
        now: Timestamp,
    ) -> DomainResult<u64> {
        let default = i32::from(Terms::default().reminder_days);
        let remind = async {
            let mut transaction = self.pool.begin().await?;
            // The row locks let one of two servers have a bill; the other then sees `reminded_at`.
            let bills: Vec<Uuid> = sqlx::query_scalar(
                "WITH days AS ( \
                   SELECT coalesce((SELECT reminder_days FROM billing_terms), $4) AS ahead \
                 ) UPDATE bills SET reminded_at = $3 FROM days \
                 WHERE paid_at IS NULL AND voided_at IS NULL AND reminded_at IS NULL \
                   AND ahead > 0 AND due_on >= $1 AND due_on - ahead <= $1 AND issued_at <= $2 \
                 RETURNING bills.id",
            )
            .bind(today.to_sqlx())
            .bind(issued_before.to_sqlx())
            .bind(now.to_sqlx())
            .bind(default)
            .fetch_all(&mut *transaction)
            .await?;
            tell(&mut transaction, &bills, now).await?;
            transaction.commit().await?;
            Ok(bills.len() as u64)
        };
        remind
            .await
            .map_err(internal("database.billing.remind-due.failed"))
    }

    async fn void(&self, id: Uuid, reason: &str, now: Timestamp) -> DomainResult<bool> {
        let voided = sqlx::query(
            "UPDATE bills SET voided_at = $2, void_reason = $3 \
             WHERE id = $1 AND voided_at IS NULL AND paid_at IS NULL",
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
