//! Help-desk tickets.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{
    DetailsResponse, ListResponse, OpenTicketRequest, TicketCategory, TicketDetailsResponse,
    TicketResponse, TicketStatus, UpdateTicketRequest,
};
use neighborhood_core::{NewTicket, TicketChange};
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
    category: Option<TicketCategory>,
    /// Only tickets that still need somebody: neither resolved nor closed.
    #[serde(default)]
    unresolved: bool,
}

/// The committee sees every ticket, maintenance staff those assigned to them, and residents their
/// own.
#[utoipa::path(
    get,
    path = "/tickets",
    operation_id = "tickets_list",
    tag = "tickets",
    security(("bearerAuth" = [])),
    params(TicketsFilter, Page),
    responses((status = OK, description = "Tickets, urgent ones first and then the last changed", body = ListResponse<TicketResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<TicketsFilter>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<TicketResponse>, HttpError> {
    let status = filter.status.map(convert::to_ticket_status);
    let category = filter.category.map(convert::to_ticket_category);
    let (found, names) = state
        .tickets
        .list(
            &caller,
            status,
            category,
            filter.unresolved,
            None,
            paging.options()?,
        )
        .await?;
    Ok(page(found, |ticket| convert::ticket(ticket, &names)))
}

#[utoipa::path(
    post,
    path = "/tickets",
    operation_id = "tickets_open",
    tag = "tickets",
    security(("bearerAuth" = [])),
    request_body = OpenTicketRequest,
    responses((status = CREATED, description = "The new ticket", body = DetailsResponse<TicketDetailsResponse>), Failures)
)]
pub async fn open(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<OpenTicketRequest>,
) -> Result<(StatusCode, Details<TicketDetailsResponse>), HttpError> {
    let input = NewTicket {
        household_id: body.household_id,
        category: convert::to_ticket_category(body.category),
        urgent: body.urgent,
        title: body.title,
        body: body.body,
    };
    let opened = state.tickets.open(&caller, &input).await?;
    Ok((
        StatusCode::CREATED,
        details(convert::ticket_details(opened)),
    ))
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

/// The committee may change everything, and whoever has the ticket everything but closing or
/// assigning it. The person who raised it may close it, or open it again once it is resolved or
/// closed.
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
    let change = TicketChange {
        status: body.status.map(convert::to_ticket_status),
        urgent: body.urgent,
        assignee_id: body.assignee_id,
        body: body.body,
    };
    let found = state.tickets.update(&caller, id, &change).await?;
    Ok((StatusCode::CREATED, details(convert::ticket_details(found))))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::helpers::testing::{Community, Person, id};

    fn lift(c: &Community) -> Value {
        json!({
            "householdId": c.a101,
            "category": "lifts",
            "urgent": false,
            "title": "Lift",
            "body": "It is stuck.",
        })
    }

    async fn raise(c: &Community, person: &Person) -> Uuid {
        let opened = c.post(person, "/api/tickets", lift(c)).await;
        id(&opened.data(StatusCode::CREATED)["ticket"])
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_ticket_is_between_its_author_and_the_administrators(db: DbPool) {
        let c = Community::new(db).await;
        let uri = format!("/api/tickets/{}", raise(&c, &c.asha).await);
        let updates = format!("{uri}/updates");
        c.post(&c.ravi, "/api/tickets", lift(&c))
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
        assert_eq!(seen["updates"][0]["helpDesk"], true);
        assert_eq!(seen["updates"][0]["authorName"], "admin");
        assert_eq!(seen["updates"][0]["body"], "Somebody is coming.");
        let open = c.get(&c.admin, "/api/tickets?status=open").await;
        assert!(open.items().is_empty());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn residents_close_and_open_again_but_do_not_resolve(db: DbPool) {
        let c = Community::new(db).await;
        let updates = format!("/api/tickets/{}/updates", raise(&c, &c.asha).await);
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

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn administrators_hear_of_new_and_reopened_tickets(db: DbPool) {
        let c = Community::new(db).await;
        let ticket = raise(&c, &c.asha).await;
        let told = c.get(&c.admin, "/api/notifications").await.items();
        assert_eq!(told[0]["kind"], "ticket");
        assert_eq!(told[0]["subjectId"], ticket.to_string());

        let updates = format!("/api/tickets/{ticket}/updates");
        for (update, count) in [
            (json!({ "body": "Any news?" }), 1),
            (json!({ "status": "closed" }), 1),
            (json!({ "status": "open" }), 2),
        ] {
            c.post(&c.asha, &updates, update)
                .await
                .data(StatusCode::CREATED);
            assert_eq!(c.told(&c.admin).await.len(), count);
        }
        for person in [&c.asha, &c.arun, &c.ravi, &c.gate, &c.newcomer] {
            assert!(c.told(person).await.is_empty());
        }

        let settings = c.patch(&c.admin, "/api/settings", json!({ "tickets": false }));
        assert_eq!(settings.await.data(StatusCode::OK)["tickets"], false);
        raise(&c, &c.asha).await;
        assert_eq!(c.told(&c.admin).await.len(), 2);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn an_administrators_own_ticket_is_no_news_to_them(db: DbPool) {
        let c = Community::new(db).await;
        let member = format!("/api/households/{}/members/{}", c.a101, c.admin.id);
        c.join(&member).await;
        let account = format!("/api/admin/users/{}", c.gate.id);
        c.patch(&c.admin, &account, json!({ "role": "administrator" }))
            .await
            .data(StatusCode::OK);
        raise(&c, &c.admin).await;
        assert!(c.told(&c.admin).await.is_empty());
        let colleague = neighborhood_core::Actor {
            user_id: c.gate.id,
            role: neighborhood_core::Role::Administrator,
        };
        let page = neighborhood_core::PaginationOptions::new(None, None).expect("a page");
        let told = c.state.notifications.list(&colleague, true, page).await;
        assert_eq!(told.expect("listed").total, 1);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_ticket_can_be_handed_to_maintenance_staff(db: DbPool) {
        let c = Community::new(db).await;
        let duty = format!("/api/team/{}", c.newcomer.id);
        c.put(&c.admin, &duty, Some(json!({ "duty": "maintenance" })))
            .await;
        let other = raise(&c, &c.arun).await;
        let ticket = raise(&c, &c.asha).await;
        let uri = format!("/api/tickets/{ticket}");
        let updates = format!("{uri}/updates");
        assert!(c.get(&c.newcomer, "/api/tickets").await.items().is_empty());
        c.get(&c.newcomer, &uri)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");

        for body in [json!({ "urgent": true }), json!({ "assigneeId": null })] {
            let refused = c.post(&c.asha, &updates, body).await;
            assert!(refused.status.is_client_error(), "{}", refused.body);
        }
        c.post(&c.admin, &updates, json!({ "assigneeId": c.arun.id }))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        let assign = json!({ "assigneeId": c.newcomer.id, "urgent": true });
        let seen = c.post(&c.admin, &updates, assign).await;
        let seen = seen.data(StatusCode::CREATED);
        assert_eq!(seen["ticket"]["assigneeName"], "newcomer");
        assert_eq!(seen["ticket"]["urgent"], true);
        assert_eq!(seen["updates"][0]["reassigned"], true);
        assert_eq!(c.told(&c.newcomer).await, ["ticket"]);
        assert_eq!(c.told(&c.asha).await, ["ticket"]);
        let all = c.get(&c.admin, "/api/tickets?category=lifts").await.items();
        assert_eq!(id(&all[0]), ticket, "urgent ones come first");
        assert_eq!(id(&all[1]), other);

        c.post(&c.newcomer, &updates, json!({ "status": "closed" }))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        c.post(&c.asha, &updates, json!({ "body": "Hurry, please." }))
            .await
            .data(StatusCode::CREATED);
        assert_eq!(c.told(&c.newcomer).await.len(), 2);
        let done = json!({ "status": "resolved", "body": "It runs again." });
        c.post(&c.newcomer, &updates, done)
            .await
            .data(StatusCode::CREATED);
        let left = c.get(&c.newcomer, "/api/tickets?unresolved=true").await;
        assert!(left.items().is_empty());

        c.delete(&c.admin, &duty).await;
        c.get(&c.newcomer, &uri)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let seen = c.get(&c.asha, &uri).await.data(StatusCode::OK);
        assert_eq!(seen["ticket"]["assigneeId"], json!(null));
    }
}
