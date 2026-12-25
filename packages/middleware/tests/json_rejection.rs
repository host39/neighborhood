use std::sync::Mutex;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use http_body_util::BodyExt;
use neighborhood_middleware::JsonBody;
use serde::Deserialize;
use tower::ServiceExt;
use tracing_subscriber::fmt::MakeWriter as _;

#[derive(Deserialize)]
struct Input {
    limit: u32,
}

#[tokio::test]
async fn json_rejections_keep_input_values_out_of_responses_and_logs() {
    static LOG: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(|| LOG.make_writer())
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("install log capture");

    let app = Router::new().route(
        "/",
        post(|JsonBody(input): JsonBody<Input>| async move { input.limit.to_string() }),
    );
    let request = Request::builder()
        .method("POST")
        .uri("/")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"limit":"private-fixture"}"#))
        .expect("request");
    let response = app.oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("JSON response");
    assert_eq!(body["error"], "JSON fields are missing or invalid.");
    assert!(!body.to_string().contains("private-fixture"));

    let log = LOG.lock().expect("capture is available");
    let message = std::str::from_utf8(&log).expect("UTF-8 logs");
    assert!(message.contains("JSON fields are missing or invalid."));
    assert!(!message.contains("private-fixture"));
}
