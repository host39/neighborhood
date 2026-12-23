//! One search over what the caller may see.

use axum::extract::State;
use neighborhood_contracts::{DetailsResponse, SearchResponse};
use neighborhood_middleware::{HttpError, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, details};
use crate::routes::input::Failures;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(search))
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchFilter {
    /// Part of a name, label or text. One character finds nothing.
    q: String,
}

/// Homes, neighbors, tickets, visitors, posts and amenities, each as far as the caller may list
/// them. Messages are never searched: they are encrypted from device to device.
#[utoipa::path(
    get,
    path = "/search",
    operation_id = "search",
    tag = "search",
    security(("bearerAuth" = [])),
    params(SearchFilter),
    responses((status = OK, description = "What was found", body = DetailsResponse<SearchResponse>), Failures)
)]
pub async fn search(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<SearchFilter>,
) -> Result<Details<SearchResponse>, HttpError> {
    let found = state.search.search(&caller, &filter.q).await?;
    Ok(details(convert::search_results(found)))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use crate::helpers::testing::{Community, Person};

    async fn find(c: &Community, person: &Person, q: &str) -> Value {
        let found = c.get(person, &format!("/api/search?q={q}")).await;
        found.data(StatusCode::OK)
    }

    fn counts(found: &Value) -> [usize; 6] {
        [
            "homes",
            "neighbors",
            "tickets",
            "visitors",
            "posts",
            "amenities",
        ]
        .map(|kind| found[kind].as_array().expect("a list").len())
    }

    /// Something about A-101 of every kind, all with "tank" in it.
    async fn fill(c: &Community) {
        let ticket = json!({
            "householdId": c.a101, "category": "plumbing", "urgent": false,
            "title": "Tank", "body": "It leaks.",
        });
        let visitor = json!({ "householdId": c.a101, "kind": "guest", "visitorName": "Tanka" });
        let post = json!({ "title": "Cleaning", "body": "The tank is cleaned on Friday." });
        let amenity = json!({ "name": "Tank garden" });
        for (person, uri, body) in [
            (&c.asha, "/api/tickets", ticket),
            (&c.gate, "/api/visitor-requests", visitor),
            (&c.ravi, "/api/posts", post),
            (&c.admin, "/api/amenities", amenity),
        ] {
            c.post(person, uri, body).await.data(StatusCode::CREATED);
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn everybody_finds_only_what_they_may_list(db: DbPool) {
        let c = Community::new(db).await;
        fill(&c).await;
        for (person, expected) in [
            (&c.admin, [0, 0, 1, 1, 1, 1]),
            (&c.asha, [0, 0, 1, 1, 1, 1]),
            // Arun lives in the same home: the visitor is theirs too, the ticket is Asha's.
            (&c.arun, [0, 0, 0, 1, 1, 1]),
            (&c.ravi, [0, 0, 0, 0, 1, 1]),
            (&c.gate, [0, 0, 0, 1, 0, 0]),
            (&c.newcomer, [0; 6]),
        ] {
            assert_eq!(counts(&find(&c, person, "tANk").await), expected);
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn homes_are_found_by_label_and_by_name(db: DbPool) {
        let c = Community::new(db).await;
        for q in ["a-10", "ASHA"] {
            let found = find(&c, &c.admin, q).await;
            assert_eq!(found["homes"][0]["label"], "A-101", "{q}");
            assert_eq!(
                found["homes"][0]["residents"].as_array().map(Vec::len),
                Some(2)
            );
            assert_eq!(found["homes"][0]["overdue"], 0);
        }
        let rate = json!({ "price": 300, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-12", Some(rate)).await;
        c.post(&c.admin, "/api/bills/issue", json!({ "month": "2026-12" }))
            .await
            .data(StatusCode::OK);
        c.clock.advance(60 * 24 * 60);
        let found = find(&c, &c.admin, "a-10").await;
        assert_eq!(found["homes"][0]["overdue"], 1);

        // Residents find people, and no homes.
        assert_eq!(
            counts(&find(&c, &c.ravi, "a-101").await),
            [0, 2, 0, 0, 0, 0]
        );
        assert_eq!(counts(&find(&c, &c.ravi, "asha").await), [0, 1, 0, 0, 0, 0]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn wildcards_are_ordinary_characters_and_one_finds_nothing(db: DbPool) {
        let c = Community::new(db).await;
        fill(&c).await;
        for q in ["%25%25", "__", "t"] {
            assert_eq!(counts(&find(&c, &c.admin, q).await), [0; 6], "{q}");
        }
        for q in ["", "%20", &"a".repeat(101)] {
            c.get(&c.admin, &format!("/api/search?q={q}"))
                .await
                .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        }
    }
}
