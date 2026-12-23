//! Route modules. Each exposes `router()` with its OpenAPI-documented handlers; mount it here.
//!
//! The health routes are at the root and everything else is under `/api`: rsauth's routes, and
//! the application's behind its guard.

pub mod amenities;
pub mod assistant;
pub mod billing;
pub mod community;
pub mod convert;
#[cfg(feature = "docs")]
pub mod docs;
pub mod events;
pub mod gate;
pub mod gate_desk;
pub mod health;
pub mod households;
pub mod input;
pub mod notifications;
pub mod push;
pub mod search;
pub mod team;
pub mod tickets;

use neighborhood_contracts::ErrorResponse;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;
use crate::helpers::auth::Identity;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Neighborhood API",
        description = "The API of Neighborhood, a self-hosted app for a housing community: \
                       households, bills, amenities, tickets, visitors and neighbors."
    ),
    tags(
        (name = "health", description = "Liveness and readiness checks"),
        (name = "households", description = "The caller, households and who lives in them"),
        (name = "team", description = "Committee members and maintenance staff"),
        (name = "billing", description = "Maintenance rates, bills and payments"),
        (name = "amenities", description = "Amenities, their slots, and reservations"),
        (name = "tickets", description = "The help desk"),
        (name = "gate", description = "Passes, visitors, visits and how the gate works"),
        (name = "community", description = "Neighbors, messages and posts"),
        (name = "search", description = "One search over everything the caller may see"),
        (name = "assistant", description = "Questions in plain words, for administrators"),
        (name = "notifications", description = "What the caller is told about")
    ),
    components(schemas(ErrorResponse))
)]
pub struct ApiDoc;

/// Every documented route, collected into one router plus the OpenAPI document.
pub fn router(identity: &Identity) -> OpenApiRouter<AppState> {
    // utoipa fills `info.license` and `info.version` from the workspace's Cargo.toml.
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router())
        .nest("/api", identity.api(api()))
}

/// The application's own routes. Every one needs a signed-in caller.
fn api() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(households::router())
        .merge(team::router())
        .merge(billing::router())
        .merge(amenities::router())
        .merge(tickets::router())
        .merge(gate::router())
        .merge(gate_desk::router())
        .merge(community::router())
        .merge(notifications::router())
        .merge(events::router())
        .merge(push::router())
        .merge(search::router())
        .merge(assistant::router())
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};

    use crate::helpers::auth::testing::identity;
    use crate::helpers::testing::{app, request, send};

    #[tokio::test]
    async fn no_route_of_the_application_answers_without_a_token() {
        let document = super::router(&identity().await).to_openapi();
        let document = serde_json::to_value(document).expect("JSON");
        let app = app().await;
        let mut checked = 0;
        for (path, item) in document["paths"].as_object().expect("paths") {
            let rsauth = path.starts_with("/api/auth/") || path.starts_with("/api/admin/");
            if !path.starts_with("/api/") || rsauth {
                continue;
            }
            let uri = path
                .replace("{id}", "0196f6a4-7c1e-7d2a-9b3c-4d5e6f708192")
                .replace("{user_id}", "0196f6a4-7c1e-7d2a-9b3c-4d5e6f708192")
                .replace("{month}", "2026-12");
            for method in item.as_object().expect("path item").keys() {
                let method: Method = method.to_uppercase().parse().expect("a method");
                for token in [None, Some("not-a-session")] {
                    let request = request(method.clone(), &uri, token, None);
                    let response = send(app.clone(), request).await;
                    response.refused(StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
                }
                checked += 1;
            }
        }
        assert!(checked > 49, "only {checked} operations in the document");
    }

    #[tokio::test]
    async fn a_wrong_method_needs_a_token_too() {
        let request = request(Method::DELETE, "/api/me", None, None);
        let response = send(app().await, request).await;
        response.refused(StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    }
}
