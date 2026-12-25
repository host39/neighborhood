//! Passes, visitors who wait at the gate, and visits.

use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use neighborhood_contracts::{
    AdmitPassRequest, CreatePassRequest, CreateVisitorRequest, DecideVisitorRequest,
    DetailsResponse, ExpectedVisitorResponse, GateSummaryResponse, ListResponse, PassCheckResponse,
    PassCodeRequest, PassResponse, VisitResponse, VisitorRequestResponse,
};
use neighborhood_core::{NewPass, NewRequest, PassKey};
use neighborhood_middleware::{HttpError, JsonBody, PathParams, QueryParams, RawBody};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, List, details, page, whole};
use crate::routes::input::{Failures, Page};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(passes, create_pass))
        .routes(routes!(revoke_pass))
        .routes(routes!(check_pass))
        .routes(routes!(admit_pass))
        .routes(routes!(expected))
        .routes(routes!(summary))
        .routes(routes!(requests, ask))
        .routes(routes!(get_request))
        .routes(routes!(decide))
        .routes(routes!(ring))
        .routes(routes!(admit_request))
        .routes(routes!(visits))
        .routes(routes!(leave))
        .routes(routes!(photo, add_photo))
}

#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct RequestsFilter {
    /// Only requests that wait for an answer.
    #[serde(default)]
    pending: bool,
}

/// The passes of the caller's households.
#[utoipa::path(
    get,
    path = "/passes",
    operation_id = "gate_passes",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(Page),
    responses((status = OK, description = "Passes, the newest first", body = ListResponse<PassResponse>), Failures)
)]
pub async fn passes(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<PassResponse>, HttpError> {
    let found = state.gate.passes(&caller, paging.options()?).await?;
    Ok(page(found, convert::pass))
}

#[utoipa::path(
    post,
    path = "/passes",
    operation_id = "gate_create_pass",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = CreatePassRequest,
    responses((status = CREATED, description = "The new pass with its code", body = DetailsResponse<PassResponse>), Failures)
)]
pub async fn create_pass(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<CreatePassRequest>,
) -> Result<(StatusCode, Details<PassResponse>), HttpError> {
    let input = NewPass {
        household_id: body.household_id,
        kind: convert::to_visitor_kind(body.kind),
        visitor_name: body.visitor_name,
        people: body.people.unwrap_or(1),
        vehicle: body.vehicle,
        valid_from: body.valid_from,
        valid_until: body.valid_until,
        weekly: body.weekly.map(convert::to_weekly).transpose()?,
    };
    let pass = state.gate.create_pass(&caller, input).await?;
    Ok((StatusCode::CREATED, details(convert::pass(pass))))
}

/// Anybody in the household can revoke its passes.
#[utoipa::path(
    delete,
    path = "/passes/{id}",
    operation_id = "gate_revoke_pass",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The pass stopped working"), Failures)
)]
pub async fn revoke_pass(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.gate.revoke_pass(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Gate staff only. Changes nothing.
#[utoipa::path(
    post,
    path = "/passes/check",
    operation_id = "gate_check_pass",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = PassCodeRequest,
    responses((status = OK, description = "Whether the visitor may come in", body = DetailsResponse<PassCheckResponse>), Failures)
)]
pub async fn check_pass(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<PassCodeRequest>,
) -> Result<Details<PassCheckResponse>, HttpError> {
    let found = state
        .gate
        .check_pass(&caller, PassKey::Code(&body.code))
        .await?;
    Ok(details(convert::pass_check(found)))
}

/// Gate staff only. Records the visit when the pass allows it. Name the pass by its code, or by
/// its id from the expected visitors.
#[utoipa::path(
    post,
    path = "/passes/admit",
    operation_id = "gate_admit_pass",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = AdmitPassRequest,
    responses((status = OK, description = "Whether the visitor came in", body = DetailsResponse<PassCheckResponse>), Failures)
)]
pub async fn admit_pass(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<AdmitPassRequest>,
) -> Result<Details<PassCheckResponse>, HttpError> {
    let key = body.pass_id.map_or_else(
        || PassKey::Code(body.code.as_deref().unwrap_or_default()),
        PassKey::Id,
    );
    let found = state.gate.admit_pass(&caller, key, body.gate_id).await?;
    Ok(details(convert::pass_check(found)))
}

/// Gate staff only. Everybody with a pass for today, by the time it starts to work.
#[utoipa::path(
    get,
    path = "/passes/expected",
    operation_id = "gate_expected",
    tag = "gate",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Expected visitors, never with a code", body = ListResponse<ExpectedVisitorResponse>), Failures)
)]
pub async fn expected(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<List<ExpectedVisitorResponse>, HttpError> {
    let found = state.gate.expected(&caller).await?;
    Ok(whole(found, convert::expected_visitor))
}

/// Gate staff only.
#[utoipa::path(
    get,
    path = "/gate/summary",
    operation_id = "gate_summary",
    tag = "gate",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The gate today", body = DetailsResponse<GateSummaryResponse>), Failures)
)]
pub async fn summary(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<Details<GateSummaryResponse>, HttpError> {
    let summary = state.gate.summary(&caller).await?;
    Ok(details(convert::gate_summary(summary)))
}

/// Gate staff see every request, residents those for their households.
#[utoipa::path(
    get,
    path = "/visitor-requests",
    operation_id = "gate_requests",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(RequestsFilter, Page),
    responses((status = OK, description = "Requests, the newest first", body = ListResponse<VisitorRequestResponse>), Failures)
)]
pub async fn requests(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<RequestsFilter>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<VisitorRequestResponse>, HttpError> {
    let found = state
        .gate
        .requests(&caller, filter.pending, None, paging.options()?)
        .await?;
    Ok(page(found, convert::visitor_request))
}

/// Gate staff only. Asks the household about a visitor without a pass.
#[utoipa::path(
    post,
    path = "/visitor-requests",
    operation_id = "gate_ask",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = CreateVisitorRequest,
    responses((status = CREATED, description = "The request", body = DetailsResponse<VisitorRequestResponse>), Failures)
)]
pub async fn ask(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<CreateVisitorRequest>,
) -> Result<(StatusCode, Details<VisitorRequestResponse>), HttpError> {
    let request = state
        .gate
        .request(
            &caller,
            NewRequest {
                household_id: body.household_id,
                gate_id: body.gate_id,
                kind: convert::to_visitor_kind(body.kind),
                visitor_name: body.visitor_name,
                phone: body.phone,
                note: body.note,
            },
        )
        .await?;
    Ok((
        StatusCode::CREATED,
        details(convert::visitor_request(request)),
    ))
}

#[utoipa::path(
    get,
    path = "/visitor-requests/{id}",
    operation_id = "gate_get_request",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The request", body = DetailsResponse<VisitorRequestResponse>), Failures)
)]
pub async fn get_request(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<VisitorRequestResponse>, HttpError> {
    let found = state.gate.get_request(&caller, id).await?;
    Ok(details(convert::visitor_request(found)))
}

/// Gate staff only. Asks the household again, once it had time to answer (`ringFrom`).
#[utoipa::path(
    post,
    path = "/visitor-requests/{id}/ring",
    operation_id = "gate_ring",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The request", body = DetailsResponse<VisitorRequestResponse>), Failures)
)]
pub async fn ring(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<VisitorRequestResponse>, HttpError> {
    let request = state.gate.ring(&caller, id).await?;
    Ok(details(convert::visitor_request(request)))
}

/// Only somebody who belongs to the household. The first answer counts.
#[utoipa::path(
    post,
    path = "/visitor-requests/{id}/decision",
    operation_id = "gate_decide",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = DecideVisitorRequest,
    responses((status = OK, description = "The decided request", body = DetailsResponse<VisitorRequestResponse>), Failures)
)]
pub async fn decide(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<DecideVisitorRequest>,
) -> Result<Details<VisitorRequestResponse>, HttpError> {
    let answer = convert::to_answer(body.answer);
    let decided = state.gate.decide(&caller, id, answer).await?;
    Ok(details(convert::visitor_request(decided)))
}

/// Gate staff only, for an approved request.
#[utoipa::path(
    post,
    path = "/visitor-requests/{id}/admit",
    operation_id = "gate_admit_request",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The visitor came in", body = DetailsResponse<VisitorRequestResponse>), Failures)
)]
pub async fn admit_request(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<VisitorRequestResponse>, HttpError> {
    let admitted = state.gate.admit_request(&caller, id).await?;
    Ok(details(convert::visitor_request(admitted)))
}

/// Gate staff see every visit, residents those to their households since they moved in.
#[utoipa::path(
    get,
    path = "/visits",
    operation_id = "gate_visits",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(Page),
    responses((status = OK, description = "Visits, the newest first", body = ListResponse<VisitResponse>), Failures)
)]
pub async fn visits(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<VisitResponse>, HttpError> {
    let found = state.gate.visits(&caller, paging.options()?).await?;
    Ok(page(found, convert::visit))
}

/// Gate staff only. The first time counts.
#[utoipa::path(
    post,
    path = "/visits/{id}/leave",
    operation_id = "gate_leave",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The visitor left", body = DetailsResponse<VisitResponse>), Failures)
)]
pub async fn leave(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<VisitResponse>, HttpError> {
    let visit = state.gate.leave(&caller, id).await?;
    Ok(details(convert::visit(visit)))
}

/// The visitor's photo, for gate staff and the household.
#[utoipa::path(
    get,
    path = "/visitor-requests/{id}/photo",
    operation_id = "gate_photo",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses(
        (status = OK, description = "The photo", content(
            (Vec<u8> = "image/jpeg"),
            (Vec<u8> = "image/png"),
            (Vec<u8> = "image/webp")
        )),
        Failures
    )
)]
pub async fn photo(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Response, HttpError> {
    let photo = state.gate.photo(&caller, id).await?;
    let headers = [
        (CONTENT_TYPE, photo.kind.as_str()),
        (CACHE_CONTROL, "private, no-store"),
    ];
    Ok((headers, photo.bytes).into_response())
}

/// Gate staff only, while the request waits for an answer. The bytes of a JPEG, PNG or WebP of at
/// most 2 MB; a second photo replaces the first.
#[utoipa::path(
    put,
    path = "/visitor-requests/{id}/photo",
    operation_id = "gate_add_photo",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = NO_CONTENT, description = "The photo is saved"), Failures)
)]
pub async fn add_photo(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    RawBody(bytes): RawBody,
) -> Result<StatusCode, HttpError> {
    state.gate.add_photo(&caller, id, bytes.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Method, Request, StatusCode};
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use crate::helpers::testing::{Community, Person, id, request, send, text};

    /// Asha's pass for Meera, for the next twelve hours or, with `weekly`, the next ten days.
    fn pass_body(c: &Community, weekly: Option<Value>) -> Value {
        let hours = if weekly.is_some() { 240 } else { 12 };
        let mut body = json!({
            "householdId": c.a101,
            "kind": "guest",
            "visitorName": "Meera",
            "validFrom": c.at(0),
            "validUntil": c.at(hours * 60),
        });
        if let Some(weekly) = weekly {
            body["weekly"] = weekly;
        }
        body
    }

    async fn pass(c: &Community, weekly: Option<Value>) -> Value {
        c.post(&c.asha, "/api/passes", pass_body(c, weekly))
            .await
            .data(StatusCode::CREATED)
    }

    /// Tries to come in with the pass and returns the refusal, `null` for none.
    async fn admit(c: &Community, pass: &Value) -> Value {
        let body = json!({ "code": text(pass, "code") });
        c.post(&c.gate, "/api/passes/admit", body)
            .await
            .data(StatusCode::OK)["refusal"]
            .take()
    }

    async fn ask(c: &Community) -> Value {
        let body = json!({
            "householdId": c.a101,
            "kind": "delivery",
            "visitorName": "Courier",
            "note": "Two parcels",
        });
        c.post(&c.gate, "/api/visitor-requests", body)
            .await
            .data(StatusCode::CREATED)
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_single_pass_lets_one_visit_in(db: DbPool) {
        let c = Community::new(db).await;
        let pass = pass(&c, None).await;
        let code = json!({ "code": text(&pass, "code") });
        let check = c.post(&c.gate, "/api/passes/check", code.clone()).await;
        let check = check.data(StatusCode::OK);
        assert_eq!(check["allowed"], true);
        assert_eq!(check["pass"]["householdLabel"], "A-101");
        assert!(check["pass"]["code"].is_null());

        let admit = || c.post(&c.gate, "/api/passes/admit", code.clone());
        let (one, two, three) = tokio::join!(admit(), admit(), admit());
        let mut allowed = 0;
        for response in [one, two, three] {
            let answer = response.data(StatusCode::OK);
            if answer["allowed"] == true {
                allowed += 1;
            } else {
                assert_eq!(answer["refusal"], "used");
            }
        }
        assert_eq!(allowed, 1);
        assert_eq!(c.get(&c.gate, "/api/visits").await.items().len(), 1);
        let visits = c.get(&c.arun, "/api/visits").await.items();
        assert_eq!(visits[0]["visitorName"], "Meera");
        assert_eq!(visits[0]["passId"], pass["id"]);
        assert!(c.get(&c.ravi, "/api/visits").await.items().is_empty());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_recurring_pass_keeps_to_its_hours(db: DbPool) {
        let c = Community::new(db).await;
        let hours = json!({ "days": ["monday", "tuesday"], "from": "09:00:00", "to": "11:00:00" });
        let pass = pass(&c, Some(hours.clone())).await;
        assert_eq!(pass["weekly"], hours);
        for (minutes, refusal) in [
            (0, json!(null)),
            (60, json!(null)),
            (60, json!("outside_hours")),
            (22 * 60, json!(null)),
            (24 * 60, json!("outside_hours")),
        ] {
            c.clock.advance(minutes);
            assert_eq!(admit(&c, &pass).await, refusal, "{}", c.at(0));
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn passes_end_when_they_should(db: DbPool) {
        let c = Community::new(db).await;
        let revoked = pass(&c, None).await;
        let uri = format!("/api/passes/{}", id(&revoked));
        c.delete(&c.ravi, &uri)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        let gone = c.delete(&c.arun, &uri).await;
        assert_eq!(gone.status, StatusCode::NO_CONTENT);
        assert_eq!(admit(&c, &revoked).await, "revoked");

        let orphaned = pass(&c, None).await;
        let member = format!("/api/households/{}/members/{}", c.a101, c.asha.id);
        c.delete(&c.admin, &member).await;
        assert_eq!(admit(&c, &orphaned).await, "revoked");
        assert!(c.get(&c.arun, "/api/passes").await.items().is_empty());
        c.join(&member).await;

        let disabled = pass(&c, None).await;
        let account = format!("/api/admin/users/{}", c.asha.id);
        c.patch(&c.admin, &account, json!({ "disabled": true }))
            .await
            .data(StatusCode::OK);
        assert_eq!(admit(&c, &disabled).await, "revoked");
        c.patch(&c.admin, &account, json!({ "disabled": false }))
            .await
            .data(StatusCode::OK);

        c.clock.advance(24 * 60);
        assert_eq!(admit(&c, &disabled).await, "expired");
        let unknown = c
            .post(&c.gate, "/api/passes/admit", json!({ "code": "00000000" }))
            .await
            .data(StatusCode::OK);
        assert_eq!(unknown["refusal"], "unknown");
        assert_eq!(unknown["pass"], json!(null));
        assert!(c.get(&c.gate, "/api/visits").await.items().is_empty());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn passes_belong_to_residents_and_codes_to_the_gate(db: DbPool) {
        let c = Community::new(db).await;
        let made = pass(&c, None).await;
        let code = json!({ "code": text(&made, "code") });
        for uri in ["/api/passes/check", "/api/passes/admit"] {
            c.post(&c.asha, uri, code.clone())
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
        c.get(&c.gate, "/api/passes")
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        assert!(c.get(&c.ravi, "/api/passes").await.items().is_empty());
        let body = pass_body(&c, None);
        for person in [&c.ravi, &c.gate, &c.newcomer, &c.admin] {
            c.post(person, "/api/passes", body.clone())
                .await
                .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_household_answers_for_its_visitor(db: DbPool) {
        let c = Community::new(db).await;
        let waiting = ask(&c).await;
        let uri = format!("/api/visitor-requests/{}", id(&waiting));
        assert_eq!(waiting["status"], "pending");
        assert_eq!(c.told(&c.asha).await, ["visitor_request"]);
        assert_eq!(c.told(&c.arun).await, ["visitor_request"]);
        assert!(c.told(&c.ravi).await.is_empty());

        let (admit, decision) = (format!("{uri}/admit"), format!("{uri}/decision"));
        c.post(&c.gate, &admit, json!({}))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "REQUEST_NOT_APPROVED");
        let yes = json!({ "answer": "let_in" });
        for person in [&c.ravi, &c.gate, &c.admin, &c.newcomer] {
            c.post(person, &decision, yes.clone())
                .await
                .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        }
        let decided = c.post(&c.arun, &decision, yes).await;
        assert_eq!(decided.data(StatusCode::OK)["status"], "approved");
        let late = c
            .post(&c.asha, &decision, json!({ "answer": "deny" }))
            .await;
        late.refused(StatusCode::UNPROCESSABLE_ENTITY, "REQUEST_CLOSED");
        assert_eq!(late.body["details"]["status"], "approved");

        c.post(&c.arun, &admit, json!({}))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let (one, two) = tokio::join!(
            c.post(&c.gate, &admit, json!({})),
            c.post(&c.admin, &admit, json!({}))
        );
        let mut statuses = [one.status, two.status];
        statuses.sort_unstable();
        assert_eq!(statuses, [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY]);
        let seen = c.get(&c.asha, &uri).await.data(StatusCode::OK);
        assert_eq!(seen["status"], "admitted");
        assert_eq!(c.get(&c.asha, "/api/visits").await.items().len(), 1);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn two_answers_at_once_leave_one(db: DbPool) {
        let c = Community::new(db).await;
        let uri = format!("/api/visitor-requests/{}/decision", id(&ask(&c).await));
        let (yes, no) = tokio::join!(
            c.post(&c.asha, &uri, json!({ "answer": "let_in" })),
            c.post(&c.arun, &uri, json!({ "answer": "deny" }))
        );
        let mut statuses = [yes.status, no.status];
        statuses.sort_unstable();
        assert_eq!(statuses, [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn requests_and_approvals_run_out(db: DbPool) {
        let c = Community::new(db).await;
        let first = format!("/api/visitor-requests/{}", id(&ask(&c).await));
        c.clock.advance(15);
        c.post(
            &c.asha,
            &format!("{first}/decision"),
            json!({ "answer": "let_in" }),
        )
        .await
        .refused(StatusCode::UNPROCESSABLE_ENTITY, "REQUEST_CLOSED");
        let seen = c.get(&c.gate, &first).await.data(StatusCode::OK);
        assert_eq!(seen["status"], "expired");
        let pending = c.get(&c.gate, "/api/visitor-requests?pending=true").await;
        assert!(pending.items().is_empty());

        let second = format!("/api/visitor-requests/{}", id(&ask(&c).await));
        c.post(
            &c.asha,
            &format!("{second}/decision"),
            json!({ "answer": "let_in" }),
        )
        .await
        .data(StatusCode::OK);
        c.clock.advance(60);
        c.post(&c.gate, &format!("{second}/admit"), json!({}))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "REQUEST_NOT_APPROVED");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn photos_are_images_for_the_household_only(db: DbPool) {
        let c = Community::new(db).await;
        let uri = format!("/api/visitor-requests/{}/photo", id(&ask(&c).await));
        let png = b"\x89PNG\r\n\x1a\nrest".to_vec();
        let upload = |person: &Person, bytes: Vec<u8>| {
            let request = Request::builder()
                .method(Method::PUT)
                .uri(&uri)
                .header("authorization", format!("Bearer {}", person.token))
                .header("content-type", "text/html")
                .body(Body::from(bytes))
                .expect("request");
            send(c.app.clone(), request)
        };
        upload(&c.asha, png.clone())
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        upload(&c.gate, b"<script>".to_vec())
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        upload(&c.gate, vec![0; 2 * 1024 * 1024 + 1])
            .await
            .refused(StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE");
        let mut largest = png.clone();
        largest.resize(2 * 1024 * 1024, 0);
        assert_eq!(
            upload(&c.gate, largest).await.status,
            StatusCode::NO_CONTENT
        );
        let saved = upload(&c.gate, png.clone()).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT);

        let photo = c.get(&c.asha, &uri).await;
        assert_eq!(photo.status, StatusCode::OK);
        assert_eq!(photo.headers["content-type"], "image/png");
        assert_eq!(photo.headers["cache-control"], "private, no-store");
        assert_eq!(photo.headers["x-content-type-options"], "nosniff");
        assert_eq!(photo.bytes, png);
        c.get(&c.ravi, &uri)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        let anonymous = send(c.app.clone(), request(Method::GET, &uri, None, None)).await;
        anonymous.refused(StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn new_residents_see_no_earlier_visitors(db: DbPool) {
        let c = Community::new(db).await;
        let earlier = format!("/api/visitor-requests/{}", id(&ask(&c).await));
        assert_eq!(admit(&c, &pass(&c, None).await).await, json!(null));
        c.clock.advance(5);
        let member = format!("/api/households/{}/members/{}", c.a101, c.newcomer.id);
        c.join(&member).await;
        c.get(&c.newcomer, &earlier)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        c.post(
            &c.newcomer,
            &format!("{earlier}/decision"),
            json!({ "answer": "let_in" }),
        )
        .await
        .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        for uri in ["/api/visitor-requests", "/api/visits"] {
            assert!(c.get(&c.newcomer, uri).await.items().is_empty(), "{uri}");
            assert_eq!(c.get(&c.asha, uri).await.items().len(), 1, "{uri}");
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn old_visitors_are_deleted(db: DbPool) {
        let c = Community::new(db).await;
        let waiting = ask(&c).await;
        assert_eq!(admit(&c, &pass(&c, None).await).await, json!(null));
        c.clock.advance(89 * 24 * 60);
        assert_eq!(c.state.gate.purge().await.expect("purged"), 0);
        c.clock.advance(3 * 24 * 60);
        assert_eq!(c.state.gate.purge().await.expect("purged"), 3);
        let uri = format!("/api/visitor-requests/{}", id(&waiting));
        c.get(&c.gate, &uri)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        assert!(c.state.notifications.purge().await.expect("purged") > 0);
        assert!(c.told(&c.asha).await.is_empty());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn an_empty_household_cannot_be_asked(db: DbPool) {
        let c = Community::new(db).await;
        let empty = c.household("C-3", 700).await;
        let body = json!({ "householdId": empty, "kind": "cab", "visitorName": "Driver" });
        c.post(&c.gate, "/api/visitor-requests", body)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "HOUSEHOLD_EMPTY");
        let body = json!({ "householdId": c.a101, "kind": "cab", "visitorName": "Driver" });
        c.post(&c.asha, "/api/visitor-requests", body)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
    }
}
