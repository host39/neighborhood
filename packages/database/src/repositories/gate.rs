use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Weekday;
use jiff_sqlx::ToSqlx;
use neighborhood_core::{
    Answer, Decision, DomainResult, GateRepository, ImageKind, Notification, PaginatedResult,
    PaginationOptions, Pass, PassKey, PassStanding, Photo, Relation, RequestFilter, Visit,
    VisitFilter, VisitorKind, VisitorRequest, VisitorScope, WeeklyWindow,
};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::news::CHANNEL;
use crate::repositories::shared::{
    Columns, count, insert_notifications, internal, unreadable, window,
};
use crate::types::DbPool;

/// The household is in use and the person who made the pass lives there.
const VOUCHED: &str = "(archived_at IS NULL AND EXISTS ( \
     SELECT FROM household_members AS maker \
     WHERE maker.household_id = passes.household_id AND maker.user_id = created_by))";

const REQUEST: &str = "SELECT visitor_requests.*, label, EXISTS ( \
       SELECT FROM visitor_photos WHERE request_id = visitor_requests.id \
     ) AS has_photo FROM visitor_requests JOIN households ON households.id = household_id ";

const VISIT: &str = "SELECT visits.*, label, ( \
       SELECT answered_as FROM visitor_requests WHERE id = request_id \
     ) AS answered_as FROM visits JOIN households ON households.id = household_id ";

#[derive(Clone, Debug)]
pub struct SqlxGateRepository {
    pool: DbPool,
}

impl SqlxGateRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

/// A scope as two arrays: the households, and since when each one's visitors are shown. No
/// arrays show everybody.
type ScopeArrays = (Option<Vec<Uuid>>, Option<Vec<jiff_sqlx::Timestamp>>);

fn arrays(scope: &VisitorScope) -> ScopeArrays {
    match scope {
        VisitorScope::Everybody => (None, None),
        VisitorScope::Homes(homes) => (
            Some(homes.iter().map(|(id, _)| *id).collect()),
            Some(homes.iter().map(|(_, since)| since.to_sqlx()).collect()),
        ),
    }
}

/// The condition for [`arrays`] bound as `$1` and `$2`, on the time column `at`.
fn within(at: &str) -> String {
    format!(
        "($1::uuid[] IS NULL OR EXISTS ( \
           SELECT FROM unnest($1, $2::timestamptz[]) AS home (id, since) \
           WHERE home.id = household_id AND {at} >= home.since))"
    )
}

fn weekly(row: &PgRow) -> sqlx::Result<Option<WeeklyWindow>> {
    let days: Option<Vec<i16>> = row.try_get("days")?;
    let (Some(days), Some(from), Some(to)) = (
        days,
        row.optional_clock("from_time")?,
        row.optional_clock("to_time")?,
    ) else {
        return Ok(None);
    };
    let days = days
        .into_iter()
        .map(|day| {
            i8::try_from(day)
                .ok()
                .and_then(|day| Weekday::from_monday_one_offset(day).ok())
                .ok_or_else(|| unreadable("days"))
        })
        .collect::<sqlx::Result<Vec<Weekday>>>()?;
    Ok(Some(WeeklyWindow { days, from, to }))
}

fn pass(row: &PgRow) -> sqlx::Result<Pass> {
    Ok(Pass {
        id: row.try_get("id")?,
        household_id: row.try_get("household_id")?,
        household_label: row.try_get("label")?,
        created_by: row.try_get("created_by")?,
        kind: row.label("kind", VisitorKind::parse)?,
        visitor_name: row.try_get("visitor_name")?,
        people: row.unsigned("people")?,
        vehicle: row.try_get("vehicle")?,
        code: row.try_get("code")?,
        valid_from: row.time("valid_from")?,
        valid_until: row.time("valid_until")?,
        weekly: weekly(row)?,
        created_at: row.time("created_at")?,
        revoked_at: row.optional_time("revoked_at")?,
        used_at: row.optional_time("used_at")?,
    })
}

fn answered_as(row: &PgRow) -> sqlx::Result<Option<Relation>> {
    row.try_get::<Option<&str>, _>("answered_as")?
        .map(|label| Relation::parse(label).ok_or_else(|| unreadable("answered_as")))
        .transpose()
}

fn decision(row: &PgRow) -> sqlx::Result<Option<Decision>> {
    let (Some(at), Some(answered_as)) = (row.optional_time("decided_at")?, answered_as(row)?)
    else {
        return Ok(None);
    };
    Ok(Some(Decision {
        answer: row.label("answer", Answer::parse)?,
        answered_as,
        by: row.try_get("decided_by")?,
        at,
    }))
}

fn request(row: &PgRow) -> sqlx::Result<VisitorRequest> {
    Ok(VisitorRequest {
        id: row.try_get("id")?,
        household_id: row.try_get("household_id")?,
        household_label: row.try_get("label")?,
        kind: row.label("kind", VisitorKind::parse)?,
        visitor_name: row.try_get("visitor_name")?,
        gate_id: row.try_get("gate_id")?,
        phone: row.try_get("phone")?,
        note: row.try_get("note")?,
        created_at: row.time("created_at")?,
        rung_at: row.optional_time("rung_at")?,
        decision: decision(row)?,
        admitted_at: row.optional_time("admitted_at")?,
        has_photo: row.try_get("has_photo")?,
    })
}

fn visit(row: &PgRow) -> sqlx::Result<Visit> {
    Ok(Visit {
        id: row.try_get("id")?,
        household_id: row.try_get("household_id")?,
        household_label: row.try_get("label")?,
        pass_id: row.try_get("pass_id")?,
        request_id: row.try_get("request_id")?,
        gate_id: row.try_get("gate_id")?,
        admitted_by: row.try_get("admitted_by")?,
        answered_as: answered_as(row)?,
        kind: row.label("kind", VisitorKind::parse)?,
        visitor_name: row.try_get("visitor_name")?,
        people: row.unsigned("people")?,
        entered_at: row.time("entered_at")?,
        left_at: row.optional_time("left_at")?,
    })
}

async fn insert_visit(connection: &mut PgConnection, visit: &Visit) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO visits \
         (entered_at, people, id, household_id, gate_id, pass_id, request_id, admitted_by, kind, \
          visitor_name) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(visit.entered_at.to_sqlx())
    .bind(i32::from(visit.people))
    .bind(visit.id)
    .bind(visit.household_id)
    .bind(visit.gate_id)
    .bind(visit.pass_id)
    .bind(visit.request_id)
    .bind(visit.admitted_by)
    .bind(visit.kind.as_str())
    .bind(&visit.visitor_name)
    .execute(connection)
    .await?;
    Ok(())
}

#[async_trait]
impl GateRepository for SqlxGateRepository {
    async fn insert_pass(&self, pass: &Pass) -> DomainResult<()> {
        let weekly = pass.weekly.as_ref();
        let days: Option<Vec<i16>> = weekly.map(|window| {
            window
                .days
                .iter()
                .map(|day| i16::from(day.to_monday_one_offset()))
                .collect()
        });
        sqlx::query(
            "INSERT INTO passes (valid_from, valid_until, created_at, from_time, to_time, \
             people, id, household_id, created_by, kind, visitor_name, vehicle, code, days) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
        )
        .bind(pass.valid_from.to_sqlx())
        .bind(pass.valid_until.to_sqlx())
        .bind(pass.created_at.to_sqlx())
        .bind(weekly.map(|window| window.from.to_sqlx()))
        .bind(weekly.map(|window| window.to.to_sqlx()))
        .bind(i32::from(pass.people))
        .bind(pass.id)
        .bind(pass.household_id)
        .bind(pass.created_by)
        .bind(pass.kind.as_str())
        .bind(&pass.visitor_name)
        .bind(&pass.vehicle)
        .bind(&pass.code)
        .bind(days)
        .execute(&self.pool)
        .await
        .map_err(internal("database.gate.insert-pass.failed"))?;
        Ok(())
    }

    async fn passes(
        &self,
        households: &[Uuid],
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Pass>> {
        let (limit, offset) = window(page);
        let from = format!(
            "FROM passes JOIN households ON households.id = household_id \
             WHERE household_id = ANY ($1) AND {VOUCHED}"
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT passes.*, label {from} ORDER BY passes.id DESC LIMIT $2 OFFSET $3"
        )))
        .bind(households)
        .bind(limit)
        .bind(offset)
        .try_map(|row| pass(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) {from}")))
            .bind(households)
            .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.gate.passes.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn pass(&self, id: Uuid) -> DomainResult<Option<Pass>> {
        sqlx::query(
            "SELECT passes.*, label FROM passes \
             JOIN households ON households.id = household_id WHERE passes.id = $1",
        )
        .bind(id)
        .try_map(|row| pass(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.gate.pass.failed"))
    }

    async fn find_pass(&self, key: PassKey<'_>) -> DomainResult<Option<(Pass, PassStanding)>> {
        let (code, id) = match key {
            PassKey::Code(code) => (Some(code), None),
            PassKey::Id(id) => (None, Some(id)),
        };
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT passes.*, label, {VOUCHED} AS vouched FROM passes \
             JOIN households ON households.id = household_id WHERE code = $1 OR passes.id = $2"
        )))
        .bind(code)
        .bind(id)
        .try_map(|row: PgRow| {
            let vouched = row.try_get("vouched")?;
            Ok((pass(&row)?, PassStanding { vouched }))
        })
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.gate.find-pass.failed"))
    }

    async fn expected(
        &self,
        day: Weekday,
        from: Timestamp,
        until: Timestamp,
    ) -> DomainResult<Vec<(Pass, Option<Timestamp>)>> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT * FROM ( \
               SELECT passes.*, label, ( \
                 SELECT max(entered_at) FROM visits WHERE pass_id = passes.id AND entered_at >= $2 \
               ) AS arrived_at \
               FROM passes JOIN households ON households.id = household_id \
               WHERE revoked_at IS NULL AND valid_from < $3 AND valid_until > $2 AND {VOUCHED} \
             ) AS today \
             WHERE arrived_at IS NOT NULL \
               OR CASE WHEN days IS NULL THEN used_at IS NULL ELSE $1 = ANY (days) END \
             ORDER BY id"
        )))
        .bind(i16::from(day.to_monday_one_offset()))
        .bind(from.to_sqlx())
        .bind(until.to_sqlx())
        .try_map(|row: PgRow| Ok((pass(&row)?, row.optional_time("arrived_at")?)))
        .fetch_all(&self.pool)
        .await
        .map_err(internal("database.gate.expected.failed"))
    }

    async fn revoke_pass(&self, id: Uuid, now: Timestamp) -> DomainResult<bool> {
        let revoked =
            sqlx::query("UPDATE passes SET revoked_at = $2 WHERE id = $1 AND revoked_at IS NULL")
                .bind(id)
                .bind(now.to_sqlx())
                .execute(&self.pool)
                .await
                .map_err(internal("database.gate.revoke-pass.failed"))?;
        Ok(revoked.rows_affected() == 1)
    }

    async fn admit_pass(&self, visit: &Visit) -> DomainResult<bool> {
        let admit = async {
            let mut transaction = self.pool.begin().await?;
            // The row lock lets one of two gates through; the other then sees `used_at`.
            let used = sqlx::query(
                "UPDATE passes SET used_at = coalesce(used_at, $2) \
                 WHERE id = $1 AND revoked_at IS NULL AND (days IS NOT NULL OR used_at IS NULL)",
            )
            .bind(visit.pass_id)
            .bind(visit.entered_at.to_sqlx())
            .execute(&mut *transaction)
            .await?;
            if used.rows_affected() == 0 {
                return Ok(false);
            }
            insert_visit(&mut transaction, visit).await?;
            transaction.commit().await?;
            Ok(true)
        };
        admit
            .await
            .map_err(internal("database.gate.admit-pass.failed"))
    }

    async fn insert_request(
        &self,
        request: &VisitorRequest,
        notifications: &[Notification],
    ) -> DomainResult<()> {
        let save = async {
            let mut transaction = self.pool.begin().await?;
            sqlx::query(
                "INSERT INTO visitor_requests \
                 (created_at, id, household_id, gate_id, kind, visitor_name, phone, note) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(request.created_at.to_sqlx())
            .bind(request.id)
            .bind(request.household_id)
            .bind(request.gate_id)
            .bind(request.kind.as_str())
            .bind(&request.visitor_name)
            .bind(&request.phone)
            .bind(&request.note)
            .execute(&mut *transaction)
            .await?;
            insert_notifications(&mut transaction, notifications).await?;
            transaction.commit().await
        };
        save.await
            .map_err(internal("database.gate.insert-request.failed"))
    }

    async fn requests(
        &self,
        filter: &RequestFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<VisitorRequest>> {
        let (limit, offset) = window(page);
        let (homes, since) = arrays(&filter.scope);
        let pending = filter.pending_since.map(ToSqlx::to_sqlx);
        let condition = format!(
            "{} AND ($3::timestamptz IS NULL OR \
               (answer IS NULL AND visitor_requests.created_at > $3)) \
             AND ($4::text IS NULL OR \
               strpos(lower(concat_ws(' ', label, visitor_name, phone, note)), $4) > 0)",
            within("visitor_requests.created_at")
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "{REQUEST} WHERE {condition} ORDER BY visitor_requests.id DESC LIMIT $5 OFFSET $6"
        )))
        .bind(&homes)
        .bind(&since)
        .bind(pending)
        .bind(&filter.query)
        .bind(limit)
        .bind(offset)
        .try_map(|row| request(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM visitor_requests \
             JOIN households ON households.id = household_id WHERE {condition}"
        )))
        .bind(&homes)
        .bind(&since)
        .bind(pending)
        .bind(&filter.query)
        .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.gate.requests.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn request(&self, id: Uuid) -> DomainResult<Option<VisitorRequest>> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "{REQUEST} WHERE visitor_requests.id = $1"
        )))
        .bind(id)
        .try_map(|row| request(&row))
        .fetch_optional(&self.pool)
        .await
        .map_err(internal("database.gate.request.failed"))
    }

    async fn save_photo(&self, request_id: Uuid, photo: &Photo) -> DomainResult<()> {
        // Residents who have the request on the screen already hear of it again, to see the photo.
        sqlx::query(
            "WITH saved AS ( \
               INSERT INTO visitor_photos (request_id, kind, bytes) VALUES ($1, $2, $3) \
               ON CONFLICT (request_id) DO UPDATE \
                 SET kind = excluded.kind, bytes = excluded.bytes RETURNING request_id \
             ) SELECT pg_notify($4, json_build_object('type', 'notification', 'id', id, \
               'user_id', user_id, 'subject_id', subject_id, 'kind', notifications.kind, \
               'created_at', created_at)::text) \
             FROM saved JOIN notifications ON subject_id = request_id",
        )
        .bind(request_id)
        .bind(photo.kind.as_str())
        .bind(&photo.bytes)
        .bind(CHANNEL)
        .execute(&self.pool)
        .await
        .map_err(internal("database.gate.save-photo.failed"))?;
        Ok(())
    }

    async fn photo(&self, request_id: Uuid) -> DomainResult<Option<Photo>> {
        sqlx::query("SELECT kind, bytes FROM visitor_photos WHERE request_id = $1")
            .bind(request_id)
            .try_map(|row: PgRow| {
                Ok(Photo {
                    kind: row.label("kind", ImageKind::parse)?,
                    bytes: row.try_get("bytes")?,
                })
            })
            .fetch_optional(&self.pool)
            .await
            .map_err(internal("database.gate.photo.failed"))
    }

    async fn decide(&self, id: Uuid, decision: &Decision) -> DomainResult<bool> {
        let decided = sqlx::query(
            "WITH decided AS ( \
               UPDATE visitor_requests \
               SET answer = $2, answered_as = $3, decided_by = $4, decided_at = $5 \
               WHERE id = $1 AND answer IS NULL RETURNING id, answer \
             ) SELECT pg_notify($6, json_build_object('type', 'visitor_answer', \
               'request_id', id, 'answer', answer)::text) FROM decided",
        )
        .bind(id)
        .bind(decision.answer.as_str())
        .bind(decision.answered_as.as_str())
        .bind(decision.by)
        .bind(decision.at.to_sqlx())
        .bind(CHANNEL)
        .execute(&self.pool)
        .await
        .map_err(internal("database.gate.decide.failed"))?;
        Ok(decided.rows_affected() == 1)
    }

    async fn ring(&self, id: Uuid, quiet_since: Timestamp, now: Timestamp) -> DomainResult<bool> {
        let ring = async {
            let mut transaction = self.pool.begin().await?;
            let rung = sqlx::query(
                "UPDATE visitor_requests SET rung_at = $3 \
                 WHERE id = $1 AND answer IS NULL AND coalesce(rung_at, created_at) <= $2",
            )
            .bind(id)
            .bind(quiet_since.to_sqlx())
            .bind(now.to_sqlx())
            .execute(&mut *transaction)
            .await?;
            if rung.rows_affected() == 0 {
                return Ok(false);
            }
            // Unread and not pushed yet, so it goes to every device once more.
            sqlx::query(
                "WITH told AS ( \
                   UPDATE notifications SET pushed_at = NULL, read_at = NULL \
                   WHERE subject_id = $1 RETURNING * \
                 ) SELECT pg_notify($2, json_build_object('type', 'notification', 'id', id, \
                   'user_id', user_id, 'subject_id', subject_id, 'kind', kind, \
                   'created_at', created_at)::text) FROM told",
            )
            .bind(id)
            .bind(CHANNEL)
            .execute(&mut *transaction)
            .await?;
            transaction.commit().await?;
            Ok(true)
        };
        ring.await.map_err(internal("database.gate.ring.failed"))
    }

    async fn admit_request(&self, visit: &Visit) -> DomainResult<bool> {
        let admit = async {
            let mut transaction = self.pool.begin().await?;
            let admitted = sqlx::query(
                "UPDATE visitor_requests SET admitted_at = $2 \
                 WHERE id = $1 AND answer = 'let_in' AND admitted_at IS NULL",
            )
            .bind(visit.request_id)
            .bind(visit.entered_at.to_sqlx())
            .execute(&mut *transaction)
            .await?;
            if admitted.rows_affected() == 0 {
                return Ok(false);
            }
            insert_visit(&mut transaction, visit).await?;
            transaction.commit().await?;
            Ok(true)
        };
        admit
            .await
            .map_err(internal("database.gate.admit-request.failed"))
    }

    async fn visits(
        &self,
        filter: &VisitFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Visit>> {
        let (limit, offset) = window(page);
        let (homes, since) = arrays(&filter.scope);
        let condition = within("entered_at");
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "{VISIT} WHERE {condition} ORDER BY visits.id DESC LIMIT $3 OFFSET $4"
        )))
        .bind(&homes)
        .bind(&since)
        .bind(limit)
        .bind(offset)
        .try_map(|row| visit(&row))
        .fetch_all(&self.pool);
        let total = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM visits WHERE {condition}"
        )))
        .bind(&homes)
        .bind(&since)
        .fetch_one(&self.pool);
        let (items, total) =
            tokio::try_join!(rows, total).map_err(internal("database.gate.visits.failed"))?;
        Ok(PaginatedResult {
            items,
            total: count(total),
        })
    }

    async fn leave(&self, visit_id: Uuid, now: Timestamp) -> DomainResult<Option<Visit>> {
        let leave = async {
            sqlx::query("UPDATE visits SET left_at = $2 WHERE id = $1 AND left_at IS NULL")
                .bind(visit_id)
                .bind(now.to_sqlx())
                .execute(&self.pool)
                .await?;
            sqlx::query(sqlx::AssertSqlSafe(format!("{VISIT} WHERE visits.id = $1")))
                .bind(visit_id)
                .try_map(|row| visit(&row))
                .fetch_optional(&self.pool)
                .await
        };
        leave.await.map_err(internal("database.gate.leave.failed"))
    }

    async fn tally(
        &self,
        entered_since: Timestamp,
        pending_since: Timestamp,
        denied_since: Timestamp,
    ) -> DomainResult<[u64; 3]> {
        sqlx::query(
            "SELECT \
               (SELECT count(*) FROM visits WHERE left_at IS NULL AND entered_at > $1) AS inside, \
               (SELECT count(*) FROM visitor_requests \
                 WHERE answer IS NULL AND created_at > $2) AS waiting, \
               (SELECT count(*) FROM visitor_requests \
                 WHERE answer = 'deny' AND created_at >= $3) AS denied",
        )
        .bind(entered_since.to_sqlx())
        .bind(pending_since.to_sqlx())
        .bind(denied_since.to_sqlx())
        .try_map(|row: PgRow| {
            Ok([
                row.unsigned("inside")?,
                row.unsigned("waiting")?,
                row.unsigned("denied")?,
            ])
        })
        .fetch_one(&self.pool)
        .await
        .map_err(internal("database.gate.tally.failed"))
    }

    async fn purge(&self, before: Timestamp) -> DomainResult<u64> {
        let purge = async {
            let mut transaction = self.pool.begin().await?;
            let mut purged = 0;
            for statement in [
                "DELETE FROM visits WHERE entered_at < $1",
                "DELETE FROM visitor_requests WHERE created_at < $1",
                "DELETE FROM passes WHERE valid_until < $1",
            ] {
                purged += sqlx::query(statement)
                    .bind(before.to_sqlx())
                    .execute(&mut *transaction)
                    .await?
                    .rows_affected();
            }
            transaction.commit().await?;
            Ok(purged)
        };
        purge.await.map_err(internal("database.gate.purge.failed"))
    }
}
