//! The caller, households and their members.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{
    CreateHouseholdRequest, DetailsResponse, HouseholdChoiceResponse, HouseholdDetailsResponse,
    HouseholdResponse, ListResponse, MeResponse, SaveMemberRequest, UpdateHouseholdRequest,
};
use neighborhood_core::{HouseholdChange, Membership};
use neighborhood_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, List, details, page};
use crate::routes::input::{Archived, Failures, Page};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(me))
        .routes(routes!(list, create))
        .routes(routes!(get, update))
        .routes(routes!(save_member, remove_member))
        .routes(routes!(choices))
}

#[utoipa::path(
    get,
    path = "/me",
    operation_id = "households_me",
    tag = "households",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The caller", body = DetailsResponse<MeResponse>), Failures)
)]
pub async fn me(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<Details<MeResponse>, HttpError> {
    let homes = state.households.homes(&caller).await?;
    Ok(details(MeResponse {
        user_id: caller.user_id,
        role: convert::role(caller.role),
        households: homes.into_iter().map(convert::home).collect(),
        assistant: state.assistant.answers(&caller),
    }))
}

/// Administrators only.
#[utoipa::path(
    get,
    path = "/households",
    operation_id = "households_list",
    tag = "households",
    security(("bearerAuth" = [])),
    params(Archived, Page),
    responses((status = OK, description = "Households by label", body = ListResponse<HouseholdResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<Archived>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<HouseholdResponse>, HttpError> {
    let found = state
        .households
        .list(&caller, filter.archived, paging.options()?)
        .await?;
    Ok(page(found, convert::household))
}

/// Administrators only.
#[utoipa::path(
    post,
    path = "/households",
    operation_id = "households_create",
    tag = "households",
    security(("bearerAuth" = [])),
    request_body = CreateHouseholdRequest,
    responses((status = CREATED, description = "The new household", body = DetailsResponse<HouseholdResponse>), Failures)
)]
pub async fn create(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<CreateHouseholdRequest>,
) -> Result<(StatusCode, Details<HouseholdResponse>), HttpError> {
    let created = state
        .households
        .create(&caller, &body.label, body.area)
        .await?;
    Ok((StatusCode::CREATED, details(convert::household(created))))
}

/// Administrators only.
#[utoipa::path(
    get,
    path = "/households/{id}",
    operation_id = "households_get",
    tag = "households",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The household and who lives there", body = DetailsResponse<HouseholdDetailsResponse>), Failures)
)]
pub async fn get(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<HouseholdDetailsResponse>, HttpError> {
    let found = state.households.get(&caller, id).await?;
    Ok(details(convert::household_details(found)))
}

/// Administrators only. An archived household gets no bills, and its passes stop working.
#[utoipa::path(
    patch,
    path = "/households/{id}",
    operation_id = "households_update",
    tag = "households",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = UpdateHouseholdRequest,
    responses((status = OK, description = "The changed household", body = DetailsResponse<HouseholdResponse>), Failures)
)]
pub async fn update(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<UpdateHouseholdRequest>,
) -> Result<Details<HouseholdResponse>, HttpError> {
    let change = HouseholdChange {
        label: body.label,
        area: body.area,
        archived: body.archived,
    };
    let updated = state.households.update(&caller, id, change).await?;
    Ok(details(convert::household(updated)))
}

/// Administrators only. Adds a member, or changes how one belongs to the household.
#[utoipa::path(
    put,
    path = "/households/{id}/members/{user_id}",
    operation_id = "households_save_member",
    tag = "households",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    request_body = SaveMemberRequest,
    responses((status = NO_CONTENT, description = "The person belongs to the household"), Failures)
)]
pub async fn save_member(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams((id, user_id)): PathParams<(Uuid, Uuid)>,
    JsonBody(body): JsonBody<SaveMemberRequest>,
) -> Result<StatusCode, HttpError> {
    let membership = Membership::new(
        convert::to_relation(body.relation),
        body.absent.unwrap_or_default(),
    )?;
    state
        .households
        .save_member(&caller, id, user_id, membership)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Administrators only. Passes the person made stop working.
#[utoipa::path(
    delete,
    path = "/households/{id}/members/{user_id}",
    operation_id = "households_remove_member",
    tag = "households",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The person moved out"), Failures)
)]
pub async fn remove_member(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams((id, user_id)): PathParams<(Uuid, Uuid)>,
) -> Result<StatusCode, HttpError> {
    state.households.remove_member(&caller, id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Gate staff only.
#[utoipa::path(
    get,
    path = "/gate/households",
    operation_id = "households_choices",
    tag = "households",
    security(("bearerAuth" = [])),
    params(Page),
    responses((status = OK, description = "Households a visitor can ask for", body = ListResponse<HouseholdChoiceResponse>), Failures)
)]
pub async fn choices(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<HouseholdChoiceResponse>, HttpError> {
    let found = state.households.choices(&caller, paging.options()?).await?;
    Ok(page(found, convert::household_choice))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::json;

    use crate::helpers::testing::{Community, text};

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn shows_everybody_their_own_homes(db: DbPool) {
        let c = Community::new(db).await;
        let me = c.get(&c.asha, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["role"], "resident");
        assert_eq!(me["households"][0]["label"], "A-101");
        assert_eq!(me["households"].as_array().map(Vec::len), Some(1));
        let me = c.get(&c.gate, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["role"], "gate");
        let me = c.get(&c.admin, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["role"], "administrator");
        assert_eq!(me["households"], json!([]));
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_administrators_manage_households(db: DbPool) {
        let c = Community::new(db).await;
        let uri = format!("/api/households/{}", c.a101);
        let member = format!("{uri}/members/{}", c.newcomer.id);
        for person in [&c.asha, &c.gate, &c.newcomer] {
            for response in [
                c.get(person, "/api/households").await,
                c.get(person, &uri).await,
                c.post(
                    person,
                    "/api/households",
                    json!({ "label": "X-1", "area": 1 }),
                )
                .await,
                c.patch(person, &uri, json!({ "area": 1 })).await,
                c.put(person, &member, Some(json!({ "relation": "owner" })))
                    .await,
                c.delete(person, &member).await,
            ] {
                response.refused(StatusCode::FORBIDDEN, "FORBIDDEN");
            }
        }

        let found = c.get(&c.admin, &uri).await.data(StatusCode::OK);
        assert_eq!(found["household"]["area"], 1_200);
        let names: Vec<String> = found["members"]
            .as_array()
            .expect("members")
            .iter()
            .map(|member| text(member, "name"))
            .collect();
        assert_eq!(names, ["asha", "arun"]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn refuses_labels_that_are_taken_and_bad_areas(db: DbPool) {
        let c = Community::new(db).await;
        let same = json!({ "label": " a-101 ", "area": 700 });
        c.post(&c.admin, "/api/households", same)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "LABEL_TAKEN");
        let uri = format!("/api/households/{}", c.b202);
        c.patch(&c.admin, &uri, json!({ "label": "A-101" }))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "LABEL_TAKEN");
        for area in [json!(0), json!(-1), json!(12.5), json!("large")] {
            let body = json!({ "label": "C-3", "area": area });
            c.post(&c.admin, "/api/households", body)
                .await
                .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn gate_staff_see_labels_only_and_cannot_be_residents(db: DbPool) {
        let c = Community::new(db).await;
        let homes = c.get(&c.gate, "/api/gate/households").await.items();
        assert_eq!(homes.len(), 2);
        assert_eq!(homes[0], json!({ "id": c.a101, "label": "A-101" }));
        c.get(&c.asha, "/api/gate/households")
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");

        let uri = format!("/api/households/{}/members/{}", c.a101, c.gate.id);
        c.join(&uri)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "GATE_STAFF_NOT_RESIDENT");
        let uri = format!("/api/households/{}/members/{}", c.a101, c.a101);
        c.join(&uri)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn archived_households_are_nobodys_home(db: DbPool) {
        let c = Community::new(db).await;
        let uri = format!("/api/households/{}", c.a101);
        c.patch(&c.admin, &uri, json!({ "archived": true }))
            .await
            .data(StatusCode::OK);
        let me = c.get(&c.asha, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["households"], json!([]));
        assert_eq!(c.get(&c.admin, "/api/households").await.items().len(), 1);
        let all = c.get(&c.admin, "/api/households?archived=true").await;
        assert_eq!(all.items().len(), 2);

        c.patch(&c.admin, &uri, json!({ "archived": false }))
            .await
            .data(StatusCode::OK);
        let me = c.get(&c.asha, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["households"][0]["label"], "A-101");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn somebody_without_a_household_reaches_nothing(db: DbPool) {
        let c = Community::new(db).await;
        for uri in [
            "/api/rates",
            "/api/bills",
            "/api/amenities",
            "/api/reservations",
            "/api/tickets",
            "/api/passes",
            "/api/visitor-requests",
            "/api/visits",
            "/api/directory",
            "/api/conversations",
            "/api/posts",
        ] {
            c.get(&c.newcomer, uri)
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
    }
}
