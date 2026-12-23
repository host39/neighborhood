//! Committee members and maintenance staff.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{AssignDutyRequest, ListResponse, TeamMemberResponse};
use neighborhood_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, List, whole};
use crate::routes::input::Failures;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list))
        .routes(routes!(assign, end))
}

/// Administrators and the committee.
#[utoipa::path(
    get,
    path = "/team",
    operation_id = "team_list",
    tag = "team",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Everybody a ticket can be assigned to, by name", body = ListResponse<TeamMemberResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<List<TeamMemberResponse>, HttpError> {
    let team = state.team.help_desk(&caller).await?;
    Ok(whole(team, convert::team_member))
}

/// Administrators only. Replaces the duty the person had.
#[utoipa::path(
    put,
    path = "/team/{user_id}",
    operation_id = "team_assign",
    tag = "team",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    request_body = AssignDutyRequest,
    responses((status = NO_CONTENT, description = "The person has the duty"), Failures)
)]
pub async fn assign(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
    JsonBody(body): JsonBody<AssignDutyRequest>,
) -> Result<StatusCode, HttpError> {
    let duty = convert::to_duty(body.duty);
    state.team.assign(&caller, user_id, Some(duty)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Administrators only. Tickets assigned to the person go back to nobody.
#[utoipa::path(
    delete,
    path = "/team/{user_id}",
    operation_id = "team_end",
    tag = "team",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The person has no duty"), Failures)
)]
pub async fn end(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.team.assign(&caller, user_id, None).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::json;

    use crate::helpers::testing::{Community, id, text};

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn the_committee_runs_the_community_without_the_money(db: DbPool) {
        let c = Community::new(db).await;
        let duty = |person: &crate::helpers::testing::Person| format!("/api/team/{}", person.id);
        let committee = Some(json!({ "duty": "committee" }));
        for person in [&c.asha, &c.gate] {
            c.put(person, &duty(&c.asha), committee.clone())
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
        c.put(&c.admin, &duty(&c.gate), committee.clone())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "ROLE_TAKEN");
        let assigned = c.put(&c.admin, &duty(&c.asha), committee).await;
        assert_eq!(assigned.status, StatusCode::NO_CONTENT);
        let me = c.get(&c.asha, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["role"], "committee");
        assert_eq!(me["households"][0]["label"], "A-101");
        let team = c.get(&c.asha, "/api/team").await.items();
        let names: Vec<String> = team.iter().map(|member| text(member, "name")).collect();
        assert_eq!(names, ["admin", "asha"]);

        let ticket = json!({
            "householdId": c.b202,
            "category": "other",
            "urgent": true,
            "title": "Bench",
            "body": "It is broken.",
        });
        let ticket = c.post(&c.ravi, "/api/tickets", ticket).await;
        let ticket = id(&ticket.data(StatusCode::CREATED)["ticket"]);
        assert_eq!(c.told(&c.asha).await, ["ticket"]);
        let closed = json!({ "status": "closed" });
        c.post(&c.asha, &format!("/api/tickets/{ticket}/updates"), closed)
            .await
            .data(StatusCode::CREATED);
        let post = json!({ "title": "Water", "body": "Off on Sunday.", "announcement": true });
        c.post(&c.asha, "/api/posts", post)
            .await
            .data(StatusCode::CREATED);
        c.post(&c.asha, "/api/amenities", json!({ "name": "Court" }))
            .await
            .data(StatusCode::CREATED);

        c.get(&c.asha, "/api/bills").await.items();
        let rate = json!({ "price": 1, "currency": "INR" });
        for refused in [
            c.put(&c.asha, "/api/rates/2026-12", Some(rate)).await,
            c.post(&c.asha, "/api/bills/issue", json!({ "month": "2026-12" }))
                .await,
            c.get(&c.asha, "/api/households").await,
            c.get(&c.asha, "/api/gate/households").await,
        ] {
            refused.refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }

        c.delete(&c.admin, &duty(&c.asha)).await;
        let me = c.get(&c.asha, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["role"], "resident");
        c.get(&c.asha, "/api/team")
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
    }
}
