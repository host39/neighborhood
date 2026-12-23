//! Request deadline: a request whose handler, including reading its body, takes longer than
//! [`REQUEST_TIMEOUT`] gets `408 Request Timeout` and its work is dropped. One route may be given
//! more time.
//!
//! The deadline ends when the response head is ready, so a streamed response body is not cut off.
//! The server bounds the time to send headers itself (`apps/api` `helpers::serve`).

use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error_handler::HttpError;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The route that waits for something slower than the database.
#[derive(Clone, Copy, Debug)]
pub struct SlowRoute {
    pub path: &'static str,
    pub timeout: Duration,
}

pub async fn deadline(State(slow): State<SlowRoute>, request: Request, next: Next) -> Response {
    let limit = if request.uri().path() == slow.path {
        slow.timeout
    } else {
        REQUEST_TIMEOUT
    };
    match tokio::time::timeout(limit, next.run(request)).await {
        Ok(response) => response,
        Err(_) => HttpError::status(
            StatusCode::REQUEST_TIMEOUT,
            "The request took too long",
            "REQUEST_TIMEOUT",
        )
        .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::Body;
    use axum::routing::get;
    use tower::ServiceExt;

    use super::*;

    fn app() -> Router {
        let late = || async {
            tokio::time::sleep(REQUEST_TIMEOUT * 2).await;
            "late"
        };
        let slow = SlowRoute {
            path: "/model",
            timeout: REQUEST_TIMEOUT * 3,
        };
        Router::new()
            .route("/fast", get(|| async { "ok" }))
            .route("/slow", get(late))
            .route("/model", get(late))
            .layer(axum::middleware::from_fn_with_state(slow, deadline))
    }

    async fn status(path: &str) -> StatusCode {
        let request = Request::builder()
            .uri(path)
            .body(Body::empty())
            .expect("request");
        app().oneshot(request).await.expect("response").status()
    }

    #[tokio::test(start_paused = true)]
    async fn answers_408_after_the_deadline() {
        assert_eq!(status("/slow").await, StatusCode::REQUEST_TIMEOUT);
    }

    #[tokio::test(start_paused = true)]
    async fn leaves_fast_requests_and_the_slow_route_alone() {
        assert_eq!(status("/model").await, StatusCode::OK);
        assert_eq!(status("/fast").await, StatusCode::OK);
    }
}
