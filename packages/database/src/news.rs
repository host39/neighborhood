//! News for open clients, over Postgres `LISTEN` and `NOTIFY`. The repositories announce a change
//! in its own transaction, so news is heard only when the change is saved, and by every server on
//! the database.

use jiff::Timestamp;
use neighborhood_core::{Answer, DomainError, DomainResult, News, Notification, NotificationKind};
use serde::Deserialize;
use sqlx::postgres::{PgListener, PgPoolOptions};
use uuid::Uuid;

use crate::repositories::shared::internal;
use crate::types::DbPool;

pub(crate) const CHANNEL: &str = "neighborhood_news";

/// What the repositories send. It holds ids and no names.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Payload {
    Notification {
        id: Uuid,
        user_id: Uuid,
        subject_id: Uuid,
        kind: String,
        created_at: Timestamp,
    },
    VisitorAnswer {
        request_id: Uuid,
        answer: String,
    },
    Message {
        sender_id: Uuid,
        recipient_id: Uuid,
    },
}

fn news(payload: &str) -> DomainResult<News> {
    const UNREADABLE: &str = "database.news.unreadable";
    let payload =
        serde_json::from_str(payload).map_err(|error| DomainError::internal(UNREADABLE, error))?;
    Ok(match payload {
        Payload::Notification {
            id,
            user_id,
            subject_id,
            kind,
            created_at,
        } => News::Notification(Notification {
            id,
            user_id,
            kind: NotificationKind::parse(&kind)
                .ok_or_else(|| DomainError::internal(UNREADABLE, "unknown kind"))?,
            subject_id,
            created_at,
            read_at: None,
        }),
        Payload::VisitorAnswer { request_id, answer } => News::VisitorAnswer {
            request_id,
            answer: Answer::parse(&answer)
                .ok_or_else(|| DomainError::internal(UNREADABLE, "unknown answer"))?,
        },
        Payload::Message {
            sender_id,
            recipient_id,
        } => News::Message {
            sender_id,
            recipient_id,
        },
    })
}

/// Listens on a connection of its own, so it takes none from the pool.
pub struct NewsFeed(PgListener);

impl NewsFeed {
    /// Hears everything saved after this returns.
    pub async fn start(pool: &DbPool) -> DomainResult<Self> {
        let failed = || internal("database.news.listen.failed");
        let own = PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(pool.options().get_acquire_timeout())
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_lazy_with((*pool.connect_options()).clone());
        let mut listener = PgListener::connect_with(&own).await.map_err(failed())?;
        listener.listen(CHANNEL).await.map_err(failed())?;
        Ok(Self(listener))
    }

    /// The next news. `None` when the connection was lost and made again: some may be missing.
    pub async fn next(&mut self) -> DomainResult<Option<News>> {
        let heard = self
            .0
            .try_recv()
            .await
            .map_err(internal("database.news.receive.failed"))?;
        heard.map(|heard| news(heard.payload())).transpose()
    }
}
