//! Passes news from the database on to the open streams and to the push alerts.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::http::StatusCode;
use neighborhood_core::{DomainError, News};
use neighborhood_database::{DbPool, NewsFeed};
use neighborhood_middleware::HttpError;
use tokio::sync::broadcast::{self, Receiver, Sender};
use tokio::sync::oneshot;
use uuid::Uuid;

const RESTART: Duration = Duration::from_secs(1);
/// News a slow stream may fall behind before it ends.
const BACKLOG: usize = 1_024;
const PERSON_MAX: usize = 6;
/// Leaves connections for other requests ([`Limits::connections`](super::serve::Limits)).
const STREAMS_MAX: usize = 768;

#[derive(Clone, Debug)]
enum Signal {
    News(Arc<News>),
    /// Some news may be missing, or the server stops.
    Interrupted,
}

/// The open streams of each person, oldest first. A stream ends when its sender is dropped.
type Seats = Arc<Mutex<HashMap<Uuid, Vec<(Uuid, oneshot::Sender<()>)>>>>;

/// Everybody who listens for news on this server.
#[derive(Clone)]
pub struct Newsroom {
    signals: Sender<Signal>,
    seats: Seats,
}

impl Default for Newsroom {
    fn default() -> Self {
        Self {
            signals: Sender::new(BACKLOG),
            seats: Seats::default(),
        }
    }
}

impl Newsroom {
    /// Without anybody listening, nothing happens.
    pub fn publish(&self, news: News) {
        let _ = self.signals.send(Signal::News(Arc::new(news)));
    }

    /// Ends every open stream, so the clients connect again and load what they missed.
    pub fn interrupt(&self) {
        let _ = self.signals.send(Signal::Interrupted);
    }

    pub fn listen(&self) -> Listener {
        Listener(self.signals.subscribe())
    }

    /// A place for one more stream. When a person has too many, their oldest one ends: it is often
    /// what is left of a phone that changed networks.
    pub fn seat(&self, user_id: Uuid) -> Result<Seat, HttpError> {
        let mut seats = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
        if seats.values().map(Vec::len).sum::<usize>() >= STREAMS_MAX {
            return Err(HttpError::status(
                StatusCode::SERVICE_UNAVAILABLE,
                "Too many people are connected. Try again later.",
                "STREAMS_FULL",
            ));
        }
        let (keep, taken) = oneshot::channel();
        let id = Uuid::now_v7();
        let own = seats.entry(user_id).or_default();
        if own.len() >= PERSON_MAX {
            own.remove(0);
        }
        own.push((id, keep));
        Ok(Seat {
            seats: Arc::clone(&self.seats),
            user_id,
            id,
            taken,
        })
    }
}

pub struct Listener(Receiver<Signal>);

impl Listener {
    /// The next news. `None` when some may be missing, also because this listener was too slow.
    pub async fn next(&mut self) -> Option<Arc<News>> {
        match self.0.recv().await {
            Ok(Signal::News(news)) => Some(news),
            Ok(Signal::Interrupted)
            | Err(broadcast::error::RecvError::Lagged(_) | broadcast::error::RecvError::Closed) => {
                None
            }
        }
    }
}

/// Free again when dropped.
#[derive(Debug)]
pub struct Seat {
    seats: Seats,
    user_id: Uuid,
    id: Uuid,
    taken: oneshot::Receiver<()>,
}

impl Seat {
    /// Resolves when a newer stream of the same person took this place.
    pub async fn taken(&mut self) {
        let _ = (&mut self.taken).await;
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        let mut seats = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(own) = seats.get_mut(&self.user_id) {
            own.retain(|(id, _)| *id != self.id);
            if own.is_empty() {
                seats.remove(&self.user_id);
            }
        }
    }
}

/// Publishes what `feed` hears. When the feed fails, another one takes its place.
pub async fn run(db: DbPool, mut feed: NewsFeed, newsroom: Newsroom) {
    loop {
        match feed.next().await {
            Ok(Some(news)) => newsroom.publish(news),
            Ok(None) => newsroom.interrupt(),
            Err(error) => {
                report(&error);
                feed = restart(&db).await;
                newsroom.interrupt();
            }
        }
    }
}

async fn restart(db: &DbPool) -> NewsFeed {
    loop {
        tokio::time::sleep(RESTART).await;
        match NewsFeed::start(db).await {
            Ok(feed) => return feed,
            Err(error) => report(&error),
        }
    }
}

fn report(error: &DomainError) {
    let source = std::error::Error::source(error).map(ToString::to_string);
    tracing::warn!(error = %error, source, "api.news.failed");
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;
    use futures_util::FutureExt;

    use super::*;

    #[tokio::test]
    async fn a_listener_that_falls_behind_is_told() {
        let newsroom = Newsroom::default();
        let mut listener = newsroom.listen();
        let news = News::VisitorAnswer {
            request_id: Uuid::nil(),
            answer: neighborhood_core::Answer::LetIn,
        };
        newsroom.publish(news.clone());
        assert_eq!(listener.next().await.as_deref(), Some(&news));
        newsroom.interrupt();
        assert!(listener.next().await.is_none());
        for _ in 0..=BACKLOG {
            newsroom.publish(news.clone());
        }
        assert!(listener.next().await.is_none());
    }

    #[tokio::test]
    async fn a_person_has_only_so_many_streams() {
        let newsroom = Newsroom::default();
        let person = Uuid::now_v7();
        let mut seats: Vec<Seat> = (0..=PERSON_MAX)
            .map(|_| newsroom.seat(person).expect("a seat"))
            .collect();
        assert!(seats[0].taken().now_or_never().is_some());
        assert!(seats[1].taken().now_or_never().is_none());
        seats.pop();
        let _again = newsroom.seat(person).expect("a seat");
        assert!(seats[1].taken().now_or_never().is_none());
    }

    #[test]
    fn everybody_together_has_only_so_many_streams() {
        let newsroom = Newsroom::default();
        let mut seats: Vec<Seat> = (0..STREAMS_MAX)
            .map(|_| newsroom.seat(Uuid::now_v7()).expect("a seat"))
            .collect();
        let refused = newsroom.seat(Uuid::now_v7()).expect_err("full");
        assert_eq!(
            refused.into_response().status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        seats.pop();
        assert!(newsroom.seat(Uuid::now_v7()).is_ok());
    }
}
