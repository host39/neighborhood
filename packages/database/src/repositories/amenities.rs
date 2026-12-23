use async_trait::async_trait;
use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    Amenity, AmenityChange, AmenityRepository, DomainResult, NotificationKind, PaginatedResult,
    PaginationOptions, Reservation, ReservationDetails, ReservationFilter, ReserveOutcome, Slot,
    SlotDetails, notify,
};
use sqlx::Row;
use sqlx::postgres::PgRow;
use uuid::Uuid;

use crate::repositories::shared::{Columns, count, insert_notifications, internal, window};
use crate::types::DbPool;

const DETAILS: &str = "SELECT reservations.*, amenity_id, name, label, starts_at, ends_at \
     FROM reservations \
     JOIN amenity_slots ON amenity_slots.id = slot_id \
     JOIN amenities ON amenities.id = amenity_id \
     JOIN households ON households.id = household_id ";

#[derive(Clone, Debug)]
pub struct SqlxAmenityRepository {
    pool: DbPool,
}

impl SqlxAmenityRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn amenity(row: &PgRow) -> sqlx::Result<Amenity> {
    Ok(Amenity {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        description: row.try_get("description")?,
        created_at: row.time("created_at")?,
        archived_at: row.optional_time("archived_at")?,
    })
}

fn slot(row: &PgRow) -> sqlx::Result<Slot> {
    Ok(Slot {
        id: row.try_get("id")?,
        amenity_id: row.try_get("amenity_id")?,
        starts_at: row.time("starts_at")?,
        ends_at: row.time("ends_at")?,
        capacity: row.unsigned("capacity")?,
    })
}

fn details(row: &PgRow) -> sqlx::Result<ReservationDetails> {
    Ok(ReservationDetails {
        reservation: Reservation {
            id: row.try_get("id")?,
            slot_id: row.try_get("slot_id")?,
            household_id: row.try_get("household_id")?,
            created_at: row.time("created_at")?,
            cancelled_at: row.optional_time("cancelled_at")?,
        },
        amenity_id: row.try_get("amenity_id")?,
        amenity_name: row.try_get("name")?,
        household_label: row.try_get("label")?,
        starts_at: row.time("starts_at")?,
        ends_at: row.time("ends_at")?,
    })
}

#[async_trait]
impl AmenityRepository for SqlxAmenityRepository {
    async fn list(
        &self,
        archived: bool,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Amenity>> {
        let (limit, offset) = window(page);
        let rows = sqlx::query(
            "SELECT * FROM amenities WHERE ($1 OR archived_at IS NULL) \
               AND ($2::text IS NULL OR strpos(lower(concat_ws(' ', name, description)), $2) > 0) \
             ORDER BY lower(name), id LIMIT $3 OFFSET $4",
        )
        .bind(archived)
        .bind(query)
        .bind(limit)
        .bind(offset)
        .try_map(|row| amenity(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(
            "SELECT count(*) FROM amenities WHERE ($1 OR archived_at IS NULL) \
               AND ($2::text IS NULL OR strpos(lower(concat_ws(' ', name, description)), $2) > 0)",
        )
        .bind(archived)
        .bind(query)
        .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.amenities.list.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn get(&self, id: Uuid) -> DomainResult<Option<Amenity>> {
        sqlx::query("SELECT * FROM amenities WHERE id = $1")
            .bind(id)
            .try_map(|row| amenity(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.amenities.get.failed"))
    }

    async fn insert(&self, amenity: &Amenity) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO amenities (created_at, id, name, description) VALUES ($1, $2, $3, $4)",
        )
        .bind(amenity.created_at.to_sqlx())
        .bind(amenity.id)
        .bind(&amenity.name)
        .bind(&amenity.description)
        .execute(&self.pool)
        .await
        .map_err(internal("database.amenities.insert.failed"))?;
        Ok(())
    }

    async fn update(
        &self,
        id: Uuid,
        change: &AmenityChange,
        now: Timestamp,
    ) -> DomainResult<Option<Amenity>> {
        sqlx::query(
            "UPDATE amenities SET name = coalesce($2, name), \
             description = nullif(coalesce($3, description), ''), \
             archived_at = CASE WHEN $4 THEN coalesce(archived_at, $5) \
               WHEN NOT $4 THEN NULL ELSE archived_at END \
             WHERE id = $1 RETURNING *",
        )
        .bind(id)
        .bind(&change.name)
        .bind(&change.description)
        .bind(change.archived)
        .bind(now.to_sqlx())
        .try_map(|row| amenity(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.amenities.update.failed"))
    }

    async fn publish(&self, amenity_id: Uuid, slots: &[Slot]) -> DomainResult<bool> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            // One publisher at a time for each amenity, so the overlap check holds.
            sqlx::query("SELECT FROM amenities WHERE id = $1 FOR UPDATE")
                .bind(amenity_id)
                .execute(&mut *transaction)
                .await?;
            for slot in slots {
                let inserted = sqlx::query(
                    "INSERT INTO amenity_slots (starts_at, ends_at, capacity, id, amenity_id) \
                     SELECT $1, $2, $3, $4, $5 WHERE NOT EXISTS ( \
                       SELECT FROM amenity_slots WHERE amenity_id = $5 AND withdrawn_at IS NULL \
                         AND starts_at < $2 AND ends_at > $1 \
                     )",
                )
                .bind(slot.starts_at.to_sqlx())
                .bind(slot.ends_at.to_sqlx())
                .bind(i64::from(slot.capacity))
                .bind(slot.id)
                .bind(amenity_id)
                .execute(&mut *transaction)
                .await?;
                if inserted.rows_affected() == 0 {
                    transaction.rollback().await?;
                    return Ok(false);
                }
            }
            transaction.commit().await?;
            Ok(true)
        };
        save.await
            .map_err(internal("database.amenities.publish.failed"))
    }

    async fn slots(
        &self,
        amenity_id: Uuid,
        from: Timestamp,
        to: Timestamp,
        households: &[Uuid],
    ) -> DomainResult<Vec<SlotDetails>> {
        sqlx::query(
            "SELECT amenity_slots.*, count(reservations.id) AS reserved, \
               (array_agg(reservations.id) FILTER (WHERE household_id = ANY ($4)))[1] \
                 AS reservation_id \
             FROM amenity_slots \
             LEFT JOIN reservations \
               ON slot_id = amenity_slots.id AND cancelled_at IS NULL \
             WHERE amenity_id = $1 AND withdrawn_at IS NULL AND starts_at < $3 AND ends_at > $2 \
             GROUP BY amenity_slots.id ORDER BY starts_at",
        )
        .bind(amenity_id)
        .bind(from.to_sqlx())
        .bind(to.to_sqlx())
        .bind(households)
        .try_map(|row| {
            Ok(SlotDetails {
                slot: slot(&row)?,
                reserved: row.unsigned("reserved")?,
                reservation_id: row.try_get("reservation_id")?,
            })
        })
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.amenities.slots.failed"))
    }

    async fn slot(&self, id: Uuid) -> DomainResult<Option<Slot>> {
        sqlx::query("SELECT * FROM amenity_slots WHERE id = $1 AND withdrawn_at IS NULL")
            .bind(id)
            .try_map(|row| slot(&row))
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.amenities.slot.failed"))
    }

    async fn withdraw(&self, id: Uuid, now: Timestamp) -> DomainResult<bool> {
        let withdraw = async {
            let mut transaction = self.pool.begin().await?;
            // Locks the slot, so no reservation slips in behind the cancellations.
            let withdrawn = sqlx::query(
                "UPDATE amenity_slots SET withdrawn_at = $2 \
                 WHERE id = $1 AND withdrawn_at IS NULL",
            )
            .bind(id)
            .bind(now.to_sqlx())
            .execute(&mut *transaction)
            .await?;
            if withdrawn.rows_affected() == 0 {
                return Ok(false);
            }
            let told: Vec<(Uuid, Uuid)> = sqlx::query_as(
                "WITH cancelled AS ( \
                   UPDATE reservations SET cancelled_at = $2 \
                   WHERE slot_id = $1 AND cancelled_at IS NULL RETURNING id, household_id \
                 ) SELECT cancelled.id, user_id FROM cancelled JOIN household_members USING (household_id)",
            )
            .bind(id)
            .bind(now.to_sqlx())
            .fetch_all(&mut *transaction)
            .await?;
            let notifications: Vec<_> = told
                .into_iter()
                .flat_map(|(reservation, user)| {
                    notify(
                        [user],
                        NotificationKind::ReservationCancelled,
                        reservation,
                        now,
                    )
                })
                .collect();
            insert_notifications(&mut transaction, &notifications).await?;
            transaction.commit().await?;
            Ok(true)
        };
        withdraw
            .await
            .map_err(internal("database.amenities.withdraw.failed"))
    }

    async fn reserve(&self, reservation: &Reservation) -> DomainResult<ReserveOutcome> {
        let reserve = async {
            let mut transaction = self.pool.begin().await?;
            let capacity: Option<i32> = sqlx::query_scalar(
                "SELECT capacity FROM amenity_slots \
                 JOIN amenities ON amenities.id = amenity_id \
                 WHERE amenity_slots.id = $1 AND withdrawn_at IS NULL AND archived_at IS NULL \
                 FOR UPDATE OF amenity_slots",
            )
            .bind(reservation.slot_id)
            .fetch_optional(&mut *transaction)
            .await?;
            let Some(capacity) = capacity else {
                return Ok(ReserveOutcome::Gone);
            };
            let (taken, repeated): (i64, bool) = sqlx::query_as(
                "SELECT count(*), coalesce(bool_or(household_id = $2), false) \
                 FROM reservations WHERE slot_id = $1 AND cancelled_at IS NULL",
            )
            .bind(reservation.slot_id)
            .bind(reservation.household_id)
            .fetch_one(&mut *transaction)
            .await?;
            if repeated {
                return Ok(ReserveOutcome::Repeated);
            }
            if taken >= i64::from(capacity) {
                return Ok(ReserveOutcome::Full);
            }
            sqlx::query(
                "INSERT INTO reservations (created_at, id, slot_id, household_id) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(reservation.created_at.to_sqlx())
            .bind(reservation.id)
            .bind(reservation.slot_id)
            .bind(reservation.household_id)
            .execute(&mut *transaction)
            .await?;
            transaction.commit().await?;
            Ok(ReserveOutcome::Reserved)
        };
        reserve
            .await
            .map_err(internal("database.amenities.reserve.failed"))
    }

    async fn reservations(
        &self,
        filter: &ReservationFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<ReservationDetails>> {
        const WHERE: &str = "WHERE ($1::uuid[] IS NULL OR household_id = ANY ($1)) \
             AND ($2::timestamptz IS NULL OR (cancelled_at IS NULL AND ends_at > $2)) ";
        let (limit, offset) = window(page);
        let upcoming = filter.upcoming.map(ToSqlx::to_sqlx);
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "{DETAILS}{WHERE} ORDER BY CASE WHEN $2 IS NOT NULL THEN starts_at END, \
             starts_at DESC, reservations.id LIMIT $3 OFFSET $4"
        )))
        .bind(&filter.households)
        .bind(upcoming)
        .bind(limit)
        .bind(offset)
        .try_map(|row| details(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM reservations \
             JOIN amenity_slots ON amenity_slots.id = slot_id {WHERE}"
        )))
        .bind(&filter.households)
        .bind(upcoming)
        .fetch_one(&self.pool);
        let (items, total) = tokio::try_join!(rows, total)
            .map_err(internal("database.amenities.reservations.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn reservation(&self, id: Uuid) -> DomainResult<Option<ReservationDetails>> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "{DETAILS} WHERE reservations.id = $1"
        )))
        .bind(id)
        .try_map(|row| details(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.amenities.reservation.failed"))
    }

    async fn cancel(&self, id: Uuid, now: Timestamp) -> DomainResult<bool> {
        let cancelled = sqlx::query(
            "UPDATE reservations SET cancelled_at = $2 WHERE id = $1 AND cancelled_at IS NULL",
        )
        .bind(id)
        .bind(now.to_sqlx())
        .execute(&self.pool)
        .await
        .map_err(internal("database.amenities.cancel.failed"))?;
        Ok(cancelled.rows_affected() == 1)
    }
}
