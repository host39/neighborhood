//! The caller's live updates as server-sent events.

use std::convert::Infallible;
use std::time::Duration;

use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use futures_util::stream::{Stream, unfold};
use neighborhood_contracts::LiveEvent;
use neighborhood_core::Actor;
use neighborhood_middleware::HttpError;
use tokio::time::Instant;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::{Caller, Session};
use crate::helpers::news::{Listener, Seat};
use crate::routes::convert;
use crate::routes::input::Failures;

/// How often a quiet stream checks that its session still exists.
const RECHECK: Duration = Duration::from_secs(15);
/// Keeps proxies from closing a quiet stream, and finds clients that left without a word.
const KEEP_ALIVE: Duration = Duration::from_secs(15);
/// A client that connects again loads its lists, so nothing stays missing for longer.
const STREAM_MAX: Duration = Duration::from_secs(30 * 60);

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(events))
}

struct Live {
    caller: Actor,
    session: Session,
    listener: Listener,
    recheck: Instant,
    end: Instant,
    seat: Seat,
}

impl Live {
    /// The next event for the caller. `None` ends the stream.
    async fn next(&mut self) -> Option<LiveEvent> {
        loop {
            let news = tokio::select! {
                news = self.listener.next() => Some(news?),
                () = tokio::time::sleep_until(self.recheck) => None,
                () = tokio::time::sleep_until(self.end) => return None,
                () = self.seat.taken() => return None,
            };
            if news
                .as_ref()
                .is_some_and(|news| !news.concerns(&self.caller))
            {
                continue;
            }
            // Nothing goes to a session that has ended, or to a role that has changed.
            self.caller = self.session.caller().await?;
            self.recheck = Instant::now() + RECHECK;
            if let Some(news) = news
                && news.concerns(&self.caller)
            {
                return Some(convert::live_event(&news, &self.caller));
            }
        }
    }
}

/// The caller's new notifications and messages, and for gate staff every answer to a visitor
/// request, within moments. Each event's `data` is one `LiveEvent`. Connect first, then load the lists, so nothing
/// falls in between. The stream ends with the session, after half an hour, when the caller opens a
/// seventh one, and whenever something may have been missed: connect again and load the lists again.
#[utoipa::path(
    get,
    path = "/events",
    operation_id = "events_stream",
    tag = "notifications",
    security(("bearerAuth" = [])),
    responses(
        (status = OK, description = "The stream", content_type = "text/event-stream", body = LiveEvent),
        (status = SERVICE_UNAVAILABLE, description = "The server has too many streams open", body = neighborhood_contracts::ErrorResponse),
        Failures
    )
)]
pub async fn events(
    State(state): State<AppState>,
    Caller(caller): Caller,
    session: Session,
) -> Result<Response, HttpError> {
    let now = Instant::now();
    let live = Live {
        caller,
        session,
        seat: state.newsroom.seat(caller.user_id)?,
        listener: state.newsroom.listen(),
        recheck: now + RECHECK,
        end: now + STREAM_MAX,
    };
    let stream = Sse::new(stream(live)).keep_alive(KeepAlive::new().interval(KEEP_ALIVE));
    // nginx passes each event on at once instead of collecting them.
    Ok(([("x-accel-buffering", "no")], stream).into_response())
}

fn stream(live: Live) -> impl Stream<Item = Result<Event, Infallible>> {
    unfold(live, |mut live| async move {
        let event = live.next().await?;
        let event = Event::default().json_data(event).unwrap_or_else(|error| {
            tracing::error!(error = %error, "api.events.encode.failed");
            Event::default()
        });
        Some((Ok(event), live))
    })
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::body::BodyDataStream;
    use axum::http::{Method, Request, StatusCode};
    use futures_util::StreamExt;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;
    use crate::helpers::testing::{Community, Device, Person, app, id, register, request, send};

    struct Open(BodyDataStream);

    impl Open {
        async fn new(c: &Community, person: &Person) -> Self {
            let request = request(Method::GET, "/api/events", Some(&person.token), None);
            let response = c.app.clone().oneshot(request).await.expect("infallible");
            assert_eq!(response.status(), StatusCode::OK);
            Self(response.into_body().into_data_stream())
        }

        /// The next event, which must come within a few seconds. `None` when the stream ended.
        async fn next(&mut self) -> Option<Value> {
            let next = tokio::time::timeout(Duration::from_secs(5), self.0.next());
            let chunk = next.await.expect("in time")?.expect("a chunk");
            let text = String::from_utf8(chunk.to_vec()).expect("text");
            let data = text.strip_prefix("data: ").expect("an event");
            Some(serde_json::from_str(data).expect("JSON"))
        }
    }

    async fn ask(c: &Community) -> Value {
        let body = json!({ "householdId": c.a101, "kind": "guest", "visitorName": "Meera" });
        c.post(&c.gate, "/api/visitor-requests", body)
            .await
            .data(StatusCode::CREATED)
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_visitor_and_the_answer_arrive_at_once(db: DbPool) {
        let c = Community::new(db).await;
        let mut asha = Open::new(&c, &c.asha).await;
        let mut ravi = Open::new(&c, &c.ravi).await;
        let mut gate = Open::new(&c, &c.gate).await;

        let waiting = id(&ask(&c).await);
        let event = asha.next().await.expect("an event");
        assert_eq!(event["type"], "notification");
        let listed = c.get(&c.asha, "/api/notifications").await.items();
        assert_eq!(event["notification"], listed[0]);
        assert_eq!(event["notification"]["subjectId"], waiting.to_string());
        assert!(!event.to_string().contains("Meera"));

        let photo = Request::builder()
            .method(Method::PUT)
            .uri(format!("/api/visitor-requests/{waiting}/photo"))
            .header("authorization", format!("Bearer {}", c.gate.token))
            .body(Body::from(b"\x89PNG\r\n\x1a\nrest".to_vec()))
            .expect("request");
        let saved = send(c.app.clone(), photo).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT);
        assert_eq!(asha.next().await, Some(event), "told again for the photo");

        let decision = format!("/api/visitor-requests/{waiting}/decision");
        for status in [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY] {
            let answer = c.post(&c.arun, &decision, json!({ "approved": false }));
            assert_eq!(answer.await.status, status);
        }
        let expected =
            json!({ "type": "visitor_answer", "requestId": waiting, "status": "denied" });
        assert_eq!(gate.next().await, Some(expected));

        // The next thing anybody hears is the announcement, so nothing else reached them.
        let body = json!({ "title": "Water", "body": "Off on Friday." });
        c.post(&c.admin, "/api/posts", body)
            .await
            .data(StatusCode::CREATED);
        for open in [&mut asha, &mut ravi] {
            let event = open.next().await.expect("an event");
            assert_eq!(event["notification"]["kind"], "announcement");
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_message_arrives_at_both_people(db: DbPool) {
        let c = Community::new(db).await;
        let mut writer = Device::first(&c, &c.asha).await;
        Device::first(&c, &c.ravi).await;
        let group = writer.talk_to(&c, &c.asha, &c.ravi).await;
        let mut asha = Open::new(&c, &c.asha).await;
        let mut ravi = Open::new(&c, &c.ravi).await;
        let uri = format!("/api/conversations/{}", c.ravi.id);
        c.post(&c.asha, &uri, writer.seal(&group, &c.ravi, "Hello"))
            .await
            .data(StatusCode::CREATED);
        for (open, other) in [(&mut asha, c.ravi.id), (&mut ravi, c.asha.id)] {
            let expected = json!({ "type": "message", "userId": other });
            assert_eq!(open.next().await, Some(expected));
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_revoked_session_hears_nothing_more(db: DbPool) {
        let c = Community::new(db).await;
        let mut asha = Open::new(&c, &c.asha).await;
        let account = format!("/api/admin/users/{}", c.asha.id);
        c.patch(&c.admin, &account, json!({ "disabled": true }))
            .await
            .data(StatusCode::OK);
        let told = vec![c.asha.id];
        let news = neighborhood_core::notify(
            told,
            neighborhood_core::NotificationKind::Bill,
            c.a101,
            c.at(0),
        );
        c.state
            .newsroom
            .publish(neighborhood_core::News::Notification(news[0].clone()));
        assert_eq!(asha.next().await, None);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn streams_end_when_the_database_connection_is_lost(db: DbPool) {
        let c = Community::new(db.clone()).await;
        let mut asha = Open::new(&c, &c.asha).await;
        sqlx::query(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
             WHERE datname = current_database() AND query LIKE 'LISTEN%'",
        )
        .execute(&db)
        .await
        .expect("terminated");
        assert_eq!(asha.next().await, None);
        let mut asha = Open::new(&c, &c.asha).await;
        ask(&c).await;
        assert!(asha.next().await.is_some(), "a new feed took its place");
    }

    #[tokio::test(start_paused = true)]
    async fn a_quiet_stream_ends_soon_after_signing_out() {
        let app = app().await;
        let token = register(&app).await;
        let open = request(Method::GET, "/api/events", Some(&token), None);
        let response = app.clone().oneshot(open).await.expect("infallible");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "text/event-stream");
        assert_eq!(response.headers()["x-accel-buffering"], "no");

        let logout = request(Method::POST, "/api/auth/logout", Some(&token), None);
        assert!(send(app.clone(), logout).await.status.is_success());
        let started = Instant::now();
        let mut body = response.into_body().into_data_stream();
        while body.next().await.is_some() {}
        assert_eq!(started.elapsed().as_secs(), RECHECK.as_secs());
    }

    #[tokio::test(start_paused = true)]
    async fn a_stream_does_not_last_forever() {
        let app = app().await;
        let token = register(&app).await;
        let open = request(Method::GET, "/api/events", Some(&token), None);
        let response = app.clone().oneshot(open).await.expect("infallible");
        let started = Instant::now();
        let mut body = response.into_body().into_data_stream();
        while body.next().await.is_some() {}
        let lasted = started.elapsed();
        assert_eq!(lasted.as_secs(), STREAM_MAX.as_secs());
    }
}
