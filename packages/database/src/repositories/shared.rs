//! Helpers the repositories share: reading columns, driver errors, and saving notifications.

use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff_sqlx::ToSqlx;
use neighborhood_core::{DomainError, Notification, PaginationOptions};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::news::CHANNEL;

/// Maps a driver error to `DomainError::Internal` under the dotted log key `key`.
pub fn internal(key: &'static str) -> impl FnOnce(sqlx::Error) -> DomainError {
    move |error| DomainError::internal(key, error)
}

/// Whether `error` violates the constraint or unique index called `name`.
pub fn violates(error: &sqlx::Error, name: &str) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.constraint())
        == Some(name)
}

/// Whether `error` says that a referenced row does not exist.
pub fn orphaned(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(sqlx::error::DatabaseError::is_foreign_key_violation)
}

/// A row count (`bigint`), which is never negative.
pub fn count(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}

/// `LIMIT` and `OFFSET` as Postgres takes them.
pub fn window(page: PaginationOptions) -> (i64, i64) {
    (i64::from(page.limit), i64::from(page.offset))
}

/// Reads columns as the types the domain uses.
pub trait Columns {
    fn time(&self, name: &str) -> sqlx::Result<Timestamp>;
    fn optional_time(&self, name: &str) -> sqlx::Result<Option<Timestamp>>;
    fn date(&self, name: &str) -> sqlx::Result<Date>;
    fn optional_clock(&self, name: &str) -> sqlx::Result<Option<Time>>;
    /// An `integer` or `bigint` column that is never negative.
    fn unsigned<T: TryFrom<i64>>(&self, name: &str) -> sqlx::Result<T>;
    /// A text column that holds the label of an enum.
    fn label<T>(&self, name: &str, parse: fn(&str) -> Option<T>) -> sqlx::Result<T>;
}

impl Columns for PgRow {
    fn time(&self, name: &str) -> sqlx::Result<Timestamp> {
        Ok(self.try_get::<jiff_sqlx::Timestamp, _>(name)?.to_jiff())
    }

    fn optional_time(&self, name: &str) -> sqlx::Result<Option<Timestamp>> {
        let value: Option<jiff_sqlx::Timestamp> = self.try_get(name)?;
        Ok(value.map(jiff_sqlx::Timestamp::to_jiff))
    }

    fn date(&self, name: &str) -> sqlx::Result<Date> {
        Ok(self.try_get::<jiff_sqlx::Date, _>(name)?.to_jiff())
    }

    fn optional_clock(&self, name: &str) -> sqlx::Result<Option<Time>> {
        let value: Option<jiff_sqlx::Time> = self.try_get(name)?;
        Ok(value.map(jiff_sqlx::Time::to_jiff))
    }

    fn unsigned<T: TryFrom<i64>>(&self, name: &str) -> sqlx::Result<T> {
        let value = match self.try_get::<i32, _>(name) {
            Ok(value) => i64::from(value),
            Err(_) => self.try_get::<i64, _>(name)?,
        };
        T::try_from(value).map_err(|_| unreadable(name))
    }

    fn label<T>(&self, name: &str, parse: fn(&str) -> Option<T>) -> sqlx::Result<T> {
        parse(self.try_get(name)?).ok_or_else(|| unreadable(name))
    }
}

/// A value no version of this schema writes.
pub fn unreadable(name: &str) -> sqlx::Error {
    sqlx::Error::ColumnDecode {
        index: name.to_owned(),
        source: "unexpected value".into(),
    }
}

/// Saves notifications in the transaction of the event they announce. Open clients hear of them
/// when it commits ([`NewsFeed`](crate::news::NewsFeed)).
pub async fn insert_notifications(
    connection: &mut PgConnection,
    notifications: &[Notification],
) -> sqlx::Result<()> {
    if notifications.is_empty() {
        return Ok(());
    }
    let mut ids: Vec<Uuid> = Vec::with_capacity(notifications.len());
    let mut users: Vec<Uuid> = Vec::with_capacity(notifications.len());
    let mut subjects: Vec<Uuid> = Vec::with_capacity(notifications.len());
    let mut kinds: Vec<&str> = Vec::with_capacity(notifications.len());
    let mut times: Vec<jiff_sqlx::Timestamp> = Vec::with_capacity(notifications.len());
    for notification in notifications {
        ids.push(notification.id);
        users.push(notification.user_id);
        subjects.push(notification.subject_id);
        kinds.push(notification.kind.as_str());
        times.push(notification.created_at.to_sqlx());
    }
    // The join leaves out accounts that were deleted a moment ago.
    sqlx::query(
        "WITH saved AS ( \
           INSERT INTO notifications (id, user_id, subject_id, kind, created_at) \
           SELECT new.id, new.user_id, new.subject_id, new.kind, new.created_at \
           FROM unnest($1::uuid[], $2::uuid[], $3::uuid[], $4::text[], $5::timestamptz[]) \
             AS new (id, user_id, subject_id, kind, created_at) \
           JOIN auth.users ON users.id = new.user_id RETURNING * \
         ) SELECT pg_notify($6, json_build_object('type', 'notification', 'id', id, \
           'user_id', user_id, 'subject_id', subject_id, 'kind', kind, \
           'created_at', created_at)::text) FROM saved",
    )
    .bind(ids)
    .bind(users)
    .bind(subjects)
    .bind(kinds)
    .bind(times)
    .bind(CHANNEL)
    .execute(connection)
    .await?;
    Ok(())
}
