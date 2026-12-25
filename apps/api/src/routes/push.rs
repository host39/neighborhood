//! Devices that are told about a visitor while the app is closed.

use axum::extract::State;
use axum::http::StatusCode;
use base64::Engine;
use base64::alphabet::URL_SAFE;
use base64::engine::DecodePaddingMode;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
use neighborhood_contracts::{
    DetailsResponse, PushSettingsResponse, SubscribePushRequest, UnsubscribePushRequest,
};
use neighborhood_core::{DomainError, DomainResult};
use neighborhood_middleware::{HttpError, JsonBody};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::{Caller, SessionId};
use crate::routes::convert::{Details, details};
use crate::routes::input::Failures;

/// Clients differ in whether they pad.
const BASE64URL: GeneralPurpose = GeneralPurpose::new(
    &URL_SAFE,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(settings, subscribe))
        .routes(routes!(unsubscribe))
}

#[utoipa::path(
    get,
    path = "/push",
    operation_id = "push_settings",
    tag = "notifications",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Whether and how to subscribe", body = DetailsResponse<PushSettingsResponse>), Failures)
)]
pub async fn settings(
    State(state): State<AppState>,
    Caller(_): Caller,
) -> Details<PushSettingsResponse> {
    details(PushSettingsResponse {
        public_key: state.push.public_key().map(str::to_owned),
    })
}

/// Tells this device about visitors until the session ends. Call it whenever the app opens, so that
/// it is known under the session the person has now. A person can have ten devices; one more
/// replaces the oldest.
#[utoipa::path(
    put,
    path = "/push",
    operation_id = "push_subscribe",
    tag = "notifications",
    security(("bearerAuth" = [])),
    request_body = SubscribePushRequest,
    responses((status = NO_CONTENT, description = "The device is registered"), Failures)
)]
pub async fn subscribe(
    State(state): State<AppState>,
    Caller(caller): Caller,
    SessionId(session_id): SessionId,
    JsonBody(body): JsonBody<SubscribePushRequest>,
) -> Result<StatusCode, HttpError> {
    let public_key = decode("publicKey", &body.public_key)?;
    let secret = decode("secret", &body.secret)?;
    state
        .push
        .subscribe(&caller, session_id, &body.endpoint, &public_key, &secret)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Without an endpoint, none of the caller's devices is told any more.
#[utoipa::path(
    post,
    path = "/push/unsubscribe",
    operation_id = "push_unsubscribe",
    tag = "notifications",
    security(("bearerAuth" = [])),
    request_body = UnsubscribePushRequest,
    responses((status = NO_CONTENT, description = "The device is not told any more"), Failures)
)]
pub async fn unsubscribe(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<UnsubscribePushRequest>,
) -> Result<StatusCode, HttpError> {
    state
        .push
        .unsubscribe(&caller, body.endpoint.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn decode(field: &str, value: &str) -> DomainResult<Vec<u8>> {
    BASE64URL
        .decode(value)
        .map_err(|_| DomainError::validation("Send this key as base64url.").with_field(field))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::http::Method;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use super::*;
    use crate::helpers::testing::{Community, Person, app, register, request, send};

    fn device(name: &str) -> Value {
        json!({
            "endpoint": format!("https://push.example.com/{name}"),
            "publicKey": BASE64URL.encode([4; 65]),
            "secret": BASE64URL.encode([1; 16]),
        })
    }

    async fn register_device(c: &Community, person: &Person, name: &str) {
        let saved = c.put(person, "/api/push", Some(device(name))).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT, "{}", saved.body);
    }

    async fn ask(c: &Community) {
        let body = json!({ "householdId": c.a101, "kind": "guest", "visitorName": "Meera" });
        c.post(&c.gate, "/api/visitor-requests", body)
            .await
            .data(StatusCode::CREATED);
    }

    /// The names of the devices that were told, sorted.
    fn names(endpoints: &[String]) -> Vec<&str> {
        let mut names: Vec<&str> = endpoints
            .iter()
            .filter_map(|endpoint| endpoint.strip_prefix("https://push.example.com/"))
            .collect();
        names.sort_unstable();
        names
    }

    async fn devices(db: &DbPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM push_subscriptions")
            .fetch_one(db)
            .await
            .expect("counted")
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn every_device_of_the_household_is_told_once(db: DbPool) {
        let c = Community::new(db.clone()).await;
        register_device(&c, &c.asha, "asha-phone").await;
        register_device(&c, &c.asha, "asha-tablet").await;
        register_device(&c, &c.arun, "arun-gone").await;
        register_device(&c, &c.ravi, "ravi-phone").await;
        ask(&c).await;
        let told = c.phones.wait(3).await;
        assert_eq!(names(&told), ["arun-gone", "asha-phone", "asha-tablet"]);
        while devices(&db).await > 3 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        // Another look finds nothing new, and other notifications are not worth an alert.
        let (one, two) = tokio::join!(c.state.push.due(), c.state.push.due());
        assert!(one.expect("due").is_empty() && two.expect("due").is_empty());
        let body = json!({ "title": "Water", "body": "Off on Friday." });
        c.post(&c.admin, "/api/posts", body)
            .await
            .data(StatusCode::CREATED);
        assert!(c.state.push.due().await.expect("due").is_empty());
        assert_eq!(c.phones.received().len(), 3);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_busy_push_service_gets_another_try(db: DbPool) {
        let c = Community::new(db).await;
        register_device(&c, &c.asha, "busy").await;
        ask(&c).await;
        assert_eq!(names(&c.phones.wait(2).await), ["busy", "busy"]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_device_belongs_to_whoever_registered_it_last(db: DbPool) {
        let c = Community::new(db.clone()).await;
        register_device(&c, &c.asha, "shared").await;
        register_device(&c, &c.ravi, "shared").await;
        assert_eq!(devices(&db).await, 1);
        let shared = json!({ "endpoint": "https://push.example.com/shared" });
        for (person, left) in [(&c.asha, 1), (&c.ravi, 0)] {
            let gone = c
                .post(person, "/api/push/unsubscribe", shared.clone())
                .await;
            assert_eq!(gone.status, StatusCode::NO_CONTENT);
            assert_eq!(devices(&db).await, left);
        }

        for number in 0..12 {
            register_device(&c, &c.asha, &format!("phone-{number}")).await;
            c.clock.advance(1);
        }
        assert_eq!(devices(&db).await, 10);
        register_device(&c, &c.ravi, "ravi-phone").await;
        c.post(&c.asha, "/api/push/unsubscribe", json!({})).await;
        assert_eq!(devices(&db).await, 1);
        let signed_out = c.post(&c.ravi, "/api/auth/logout", json!({})).await;
        assert_eq!(signed_out.status, StatusCode::NO_CONTENT);
        assert_eq!(devices(&db).await, 0);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn refuses_what_is_no_device(db: DbPool) {
        let c = Community::new(db).await;
        for (field, value) in [
            ("endpoint", "http://push.example.com/a"),
            ("endpoint", "https://localhost/a"),
            ("publicKey", "?"),
            ("publicKey", "AAAA"),
            ("secret", "AAAA"),
        ] {
            let mut body = device("a");
            body[field] = json!(value);
            let refused = c.put(&c.asha, "/api/push", Some(body)).await;
            refused.refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
            assert_eq!(refused.body["field"], field, "{value}");
        }
    }

    #[tokio::test]
    async fn push_is_off_without_a_key() {
        let app = app().await;
        let token = register(&app).await;
        let settings = request(Method::GET, "/api/push", Some(&token), None);
        let settings = send(app.clone(), settings).await.data(StatusCode::OK);
        assert_eq!(settings["publicKey"], json!(null));
        let subscribe = request(Method::PUT, "/api/push", Some(&token), Some(device("a")));
        send(app, subscribe)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "PUSH_OFF");
    }
}
