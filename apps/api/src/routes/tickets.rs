//! Help-desk tickets.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{
    DetailsResponse, ListResponse, OpenTicketRequest, TicketDetailsResponse, TicketResponse,
    TicketStatus, UpdateTicketRequest,
};
use neighborhood_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, List, details, page};
use crate::routes::input::{Failures, Page};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, open))
        .routes(routes!(get))
        .routes(routes!(update))
}

#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TicketsFilter {
    status: Option<TicketStatus>,
}

/// Administrators see every ticket, residents their own.
#[utoipa::path(
    get,
    path = "/tickets",
    operation_id = "tickets_list",
    tag = "tickets",
    security(("bearerAuth" = [])),
    params(TicketsFilter, Page),
    responses((status = OK, description = "Tickets, the last changed first", body = ListResponse<TicketResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<TicketsFilter>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<TicketResponse>, HttpError> {
    let status = filter.status.map(convert::to_ticket_status);
    let found = state
        .tickets
        .list(&caller, status, paging.options()?)
        .await?;
    Ok(page(found, convert::ticket))
}

#[utoipa::path(
    post,
    path = "/tickets",
    operation_id = "tickets_open",
    tag = "tickets",
    security(("bearerAuth" = [])),
    request_body = OpenTicketRequest,
    responses((status = CREATED, description = "The new ticket", body = DetailsResponse<TicketResponse>), Failures)
)]
pub async fn open(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<OpenTicketRequest>,
) -> Result<(StatusCode, Details<TicketResponse>), HttpError> {
    let ticket = state
        .tickets
        .open(&caller, body.household_id, &body.title, &body.body)
        .await?;
    Ok((StatusCode::CREATED, details(convert::ticket(ticket))))
}

#[utoipa::path(
    get,
    path = "/tickets/{id}",
    operation_id = "tickets_get",
    tag = "tickets",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The ticket with its history", body = DetailsResponse<TicketDetailsResponse>), Failures)
)]
pub async fn get(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<TicketDetailsResponse>, HttpError> {
    let found = state.tickets.get(&caller, id).await?;
    Ok(details(convert::ticket_details(found)))
}

/// Administrators may set any status. The person who raised the ticket may close it, or open it
/// again once it is resolved or closed.
#[utoipa::path(
    post,
    path = "/tickets/{id}/updates",
    operation_id = "tickets_update",
    tag = "tickets",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = UpdateTicketRequest,
    responses((status = CREATED, description = "The ticket with its history", body = DetailsResponse<TicketDetailsResponse>), Failures)
)]
pub async fn update(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<UpdateTicketRequest>,
) -> Result<(StatusCode, Details<TicketDetailsResponse>), HttpError> {
    let status = body.status.map(convert::to_ticket_status);
    let found = state
        .tickets
        .update(&caller, id, status, body.body.as_deref())
        .await?;
    Ok((StatusCode::CREATED, details(convert::ticket_details(found))))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::json;

    use crate::helpers::testing::{Community, id};

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_ticket_is_between_its_author_and_the_administrators(db: DbPool) {
        let c = Community::new(db).await;
        let body = json!({ "householdId": c.a101, "title": "Lift", "body": "It is stuck." });
        let ticket = c.post(&c.asha, "/api/tickets", body.clone()).await;
        let uri = format!("/api/tickets/{}", id(&ticket.data(StatusCode::CREATED)));
        let updates = format!("{uri}/updates");
        c.post(&c.ravi, "/api/tickets", body)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");

        for person in [&c.arun, &c.ravi] {
            assert!(c.get(person, "/api/tickets").await.items().is_empty());
            c.get(person, &uri)
                .await
                .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
            c.post(person, &updates, json!({ "body": "Me too." }))
                .await
                .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        }
        c.get(&c.gate, &uri)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");

        let reply = json!({ "status": "in_progress", "body": "Somebody is coming." });
        let seen = c.post(&c.admin, &updates, reply).await;
        assert_eq!(
            seen.data(StatusCode::CREATED)["ticket"]["status"],
            "in_progress"
        );
        assert_eq!(c.told(&c.asha).await, ["ticket"]);
        let seen = c.get(&c.asha, &uri).await.data(StatusCode::OK);
        assert_eq!(seen["updates"][0]["administrator"], true);
        assert_eq!(seen["updates"][0]["body"], "Somebody is coming.");
        let open = c.get(&c.admin, "/api/tickets?status=open").await;
        assert!(open.items().is_empty());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn residents_close_and_open_again_but_do_not_resolve(db: DbPool) {
        let c = Community::new(db).await;
        let body = json!({ "householdId": c.a101, "title": "Lift", "body": "It is stuck." });
        let ticket = c.post(&c.asha, "/api/tickets", body).await;
        let updates = format!(
            "/api/tickets/{}/updates",
            id(&ticket.data(StatusCode::CREATED))
        );
        c.post(&c.asha, &updates, json!({ "status": "resolved" }))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        c.post(&c.asha, &updates, json!({ "body": "  " }))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        c.post(&c.asha, &updates, json!({ "status": "lost" }))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        for status in ["closed", "open"] {
            let seen = c.post(&c.asha, &updates, json!({ "status": status })).await;
            assert_eq!(seen.data(StatusCode::CREATED)["ticket"]["status"], status);
        }
        assert!(c.told(&c.asha).await.is_empty());
    }
}
