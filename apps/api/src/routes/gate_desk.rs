//! What the committee sets for the gate: gates, rules and the watch list.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{
    CreateGateRequest, DetailsResponse, GateResponse, GateRules, ListResponse, UpdateGateRequest,
    WatchEntryResponse, WatchRequest,
};
use neighborhood_core::GateChange;
use neighborhood_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, List, details, whole};
use crate::routes::input::Failures;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(gates, add_gate))
        .routes(routes!(update_gate))
        .routes(routes!(rules, set_rules))
        .routes(routes!(watch_list, watch))
        .routes(routes!(unwatch))
}

/// Gate staff, residents and the committee. Closed gates are listed too, for the log.
#[utoipa::path(
    get,
    path = "/gates",
    operation_id = "gates_list",
    tag = "gate",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The gates, by name", body = ListResponse<GateResponse>), Failures)
)]
pub async fn gates(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<List<GateResponse>, HttpError> {
    let gates = state.gate_desk.gates(&caller).await?;
    Ok(whole(gates, convert::gate))
}

/// The committee only.
#[utoipa::path(
    post,
    path = "/gates",
    operation_id = "gates_create",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = CreateGateRequest,
    responses((status = CREATED, description = "The new gate", body = DetailsResponse<GateResponse>), Failures)
)]
pub async fn add_gate(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<CreateGateRequest>,
) -> Result<(StatusCode, Details<GateResponse>), HttpError> {
    let gate = state.gate_desk.add_gate(&caller, &body.name).await?;
    Ok((StatusCode::CREATED, details(convert::gate(gate))))
}

/// The committee only. Nobody can come in through a closed gate; its visits stay in the log.
#[utoipa::path(
    patch,
    path = "/gates/{id}",
    operation_id = "gates_update",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = UpdateGateRequest,
    responses((status = OK, description = "The changed gate", body = DetailsResponse<GateResponse>), Failures)
)]
pub async fn update_gate(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<UpdateGateRequest>,
) -> Result<Details<GateResponse>, HttpError> {
    let change = GateChange {
        name: body.name,
        closed: body.closed,
    };
    let gate = state.gate_desk.update_gate(&caller, id, change).await?;
    Ok(details(convert::gate(gate)))
}

/// Gate staff, residents and the committee.
#[utoipa::path(
    get,
    path = "/gate/rules",
    operation_id = "gate_rules",
    tag = "gate",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "How the gate asks residents", body = DetailsResponse<GateRules>), Failures)
)]
pub async fn rules(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<Details<GateRules>, HttpError> {
    let rules = state.gate_desk.rules(&caller).await?;
    Ok(details(convert::gate_rules(rules)))
}

/// The committee only.
#[utoipa::path(
    put,
    path = "/gate/rules",
    operation_id = "gate_set_rules",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = GateRules,
    responses((status = OK, description = "The new rules", body = DetailsResponse<GateRules>), Failures)
)]
pub async fn set_rules(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<GateRules>,
) -> Result<Details<GateRules>, HttpError> {
    let rules = convert::to_gate_rules(body);
    let saved = state.gate_desk.set_rules(&caller, rules).await?;
    Ok(details(convert::gate_rules(saved)))
}

/// Administrators only. Gate staff read the reason when somebody on it stands at the gate.
#[utoipa::path(
    get,
    path = "/gate/watch-list",
    operation_id = "gate_watch_list",
    tag = "gate",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The watch list, the newest first", body = ListResponse<WatchEntryResponse>), Failures)
)]
pub async fn watch_list(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<List<WatchEntryResponse>, HttpError> {
    let entries = state.gate_desk.watch_list(&caller).await?;
    Ok(whole(entries, convert::watch_entry))
}

/// Administrators only.
#[utoipa::path(
    post,
    path = "/gate/watch-list",
    operation_id = "gate_watch",
    tag = "gate",
    security(("bearerAuth" = [])),
    request_body = WatchRequest,
    responses((status = CREATED, description = "The new entry", body = DetailsResponse<WatchEntryResponse>), Failures)
)]
pub async fn watch(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<WatchRequest>,
) -> Result<(StatusCode, Details<WatchEntryResponse>), HttpError> {
    let entry = state
        .gate_desk
        .watch(&caller, &body.name, body.phone.as_deref(), &body.reason)
        .await?;
    Ok((StatusCode::CREATED, details(convert::watch_entry(entry))))
}

/// Administrators only.
#[utoipa::path(
    delete,
    path = "/gate/watch-list/{id}",
    operation_id = "gate_unwatch",
    tag = "gate",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The entry is gone"), Failures)
)]
pub async fn unwatch(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.gate_desk.unwatch(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use crate::helpers::testing::{Community, Person, id, text};

    async fn ask(c: &Community, kind: &str, gate_id: Option<&str>) -> Value {
        let mut body = json!({
            "householdId": c.a101,
            "kind": kind,
            "visitorName": "Courier",
            "phone": "+91 98765 43210",
        });
        if let Some(gate_id) = gate_id {
            body["gateId"] = json!(gate_id);
        }
        c.post(&c.gate, "/api/visitor-requests", body)
            .await
            .data(StatusCode::CREATED)
    }

    async fn belongs(c: &Community, person: &Person, body: Value) {
        let uri = format!("/api/households/{}/members/{}", c.a101, person.id);
        let saved = c.put(&c.admin, &uri, Some(body)).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT, "{}", saved.body);
    }

    async fn rules(c: &Community, call_after: u8, absent: bool, leave: bool) {
        let body = json!({
            "callAfter": call_after,
            "askAbsentOwners": absent,
            "leaveAtGate": leave,
        });
        c.put(&c.admin, "/api/gate/rules", Some(body))
            .await
            .data(StatusCode::OK);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_the_committee_sets_up_the_gate(db: DbPool) {
        let c = Community::new(db).await;
        let defaults = json!({ "callAfter": 2, "askAbsentOwners": true, "leaveAtGate": true });
        for person in [&c.gate, &c.asha, &c.admin] {
            let read = c.get(person, "/api/gate/rules").await;
            assert_eq!(read.data(StatusCode::OK), defaults);
        }
        for uri in ["/api/gate/rules", "/api/gates"] {
            c.get(&c.newcomer, uri)
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
        for person in [&c.gate, &c.asha] {
            c.put(person, "/api/gate/rules", Some(defaults.clone()))
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
            c.post(person, "/api/gates", json!({ "name": "Main" }))
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
        let duty = format!("/api/team/{}", c.ravi.id);
        c.put(&c.admin, &duty, Some(json!({ "duty": "committee" })))
            .await;
        c.put(&c.ravi, "/api/gate/rules", Some(defaults))
            .await
            .data(StatusCode::OK);
        c.get(&c.ravi, "/api/gate/watch-list")
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let wrong = json!({ "callAfter": 0, "askAbsentOwners": true, "leaveAtGate": true });
        c.put(&c.admin, "/api/gate/rules", Some(wrong))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn visitors_come_in_through_an_open_gate(db: DbPool) {
        let c = Community::new(db).await;
        let main = c
            .post(&c.admin, "/api/gates", json!({ "name": "Main" }))
            .await;
        let main = text(&main.data(StatusCode::CREATED), "id");
        c.post(&c.admin, "/api/gates", json!({ "name": "main" }))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "GATE_NAME_TAKEN");

        let request = format!(
            "/api/visitor-requests/{}",
            id(&ask(&c, "cab", Some(&main)).await)
        );
        c.post(
            &c.asha,
            &format!("{request}/decision"),
            json!({ "answer": "let_in" }),
        )
        .await
        .data(StatusCode::OK);
        c.post(&c.gate, &format!("{request}/admit"), json!({}))
            .await
            .data(StatusCode::OK);
        let visit = c.get(&c.gate, "/api/visits").await.items().remove(0);
        assert_eq!(visit["gateId"], json!(main));
        assert_eq!(visit["answeredAs"], "owner");
        let summary = c
            .get(&c.gate, "/api/gate/summary")
            .await
            .data(StatusCode::OK);
        assert_eq!(summary["inside"], 1);

        let leave = format!("/api/visits/{}/leave", id(&visit));
        c.post(&c.asha, &leave, json!({}))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let left = c
            .post(&c.gate, &leave, json!({}))
            .await
            .data(StatusCode::OK);
        c.clock.advance(5);
        let again = c
            .post(&c.gate, &leave, json!({}))
            .await
            .data(StatusCode::OK);
        assert_eq!(left["leftAt"], again["leftAt"]);
        let summary = c
            .get(&c.gate, "/api/gate/summary")
            .await
            .data(StatusCode::OK);
        assert_eq!(summary["inside"], 0);

        let uri = format!("/api/gates/{main}");
        c.patch(&c.admin, &uri, json!({ "closed": true }))
            .await
            .data(StatusCode::OK);
        let body = json!({
            "householdId": c.a101, "gateId": main, "kind": "cab", "visitorName": "Driver"
        });
        c.post(&c.gate, "/api/visitor-requests", body)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_delivery_can_stay_at_the_gate(db: DbPool) {
        let c = Community::new(db).await;
        belongs(&c, &c.arun, json!({ "relation": "tenant" })).await;
        let leave = json!({ "answer": "leave_at_gate" });
        let answer = |request: &Value| format!("/api/visitor-requests/{}/decision", id(request));

        let parcel = ask(&c, "delivery", None).await;
        let decided = c.post(&c.arun, &answer(&parcel), leave.clone()).await;
        let decided = decided.data(StatusCode::OK);
        assert_eq!(decided["status"], "left_at_gate");
        assert_eq!(decided["answeredAs"], "tenant");
        let admit = format!("/api/visitor-requests/{}/admit", id(&parcel));
        c.post(&c.gate, &admit, json!({}))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "REQUEST_NOT_APPROVED");

        let guest = ask(&c, "guest", None).await;
        c.post(&c.arun, &answer(&guest), leave.clone())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "LEAVE_AT_GATE_REFUSED");
        rules(&c, 2, true, false).await;
        let parcel = ask(&c, "delivery", None).await;
        c.post(&c.arun, &answer(&parcel), leave)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "LEAVE_AT_GATE_REFUSED");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn the_rules_say_who_is_asked(db: DbPool) {
        let c = Community::new(db).await;
        let elsewhere = json!({ "relation": "owner", "absent": true });
        belongs(&c, &c.asha, elsewhere.clone()).await;
        let me = c.get(&c.asha, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["households"][0]["absent"], true);
        ask(&c, "guest", None).await;
        assert_eq!(c.told(&c.asha).await.len(), 1);

        rules(&c, 2, false, true).await;
        ask(&c, "guest", None).await;
        assert_eq!(c.told(&c.asha).await.len(), 1);
        assert_eq!(c.told(&c.arun).await.len(), 2);

        belongs(&c, &c.arun, elsewhere).await;
        ask(&c, "guest", None).await;
        assert_eq!(c.told(&c.asha).await.len(), 2);

        let uri = format!("/api/households/{}/members/{}", c.a101, c.arun.id);
        let body = json!({ "relation": "tenant", "absent": true });
        c.put(&c.admin, &uri, Some(body))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn the_gate_rings_again_once_nobody_answers(db: DbPool) {
        let c = Community::new(db).await;
        let request = ask(&c, "guest", None).await;
        assert_eq!(request["ringFrom"], json!(c.at(2)));
        let uri = format!("/api/visitor-requests/{}", id(&request));
        let seen = c.get(&c.asha, &uri).await.data(StatusCode::OK);
        assert_eq!(seen["ringFrom"], json!(null));
        let again = format!("{uri}/ring");
        let ring = || c.post(&c.gate, &again, json!({}));
        ring()
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "RING_TOO_SOON");

        c.post(&c.asha, "/api/notifications/read", json!({})).await;
        assert!(c.told(&c.asha).await.is_empty());
        c.clock.advance(2);
        let (one, two) = tokio::join!(ring(), ring());
        let mut statuses = [one.status, two.status];
        statuses.sort_unstable();
        assert_eq!(statuses, [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY]);
        assert_eq!(c.told(&c.asha).await, ["visitor_request"]);

        c.clock.advance(1);
        ring().await.data(StatusCode::OK);
        c.post(
            &c.asha,
            &format!("{uri}/decision"),
            json!({ "answer": "deny" }),
        )
        .await
        .data(StatusCode::OK);
        c.clock.advance(2);
        ring()
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "REQUEST_CLOSED");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_the_gate_is_warned(db: DbPool) {
        let c = Community::new(db).await;
        let entry = json!({ "name": "Ramesh", "phone": "98765 43210", "reason": "Sold fakes" });
        let entry = c.post(&c.admin, "/api/gate/watch-list", entry).await;
        let entry = entry.data(StatusCode::CREATED);
        let request = ask(&c, "guest", None).await;
        assert_eq!(request["warning"], "Sold fakes");
        let uri = format!("/api/visitor-requests/{}", id(&request));
        let seen = c.get(&c.asha, &uri).await.data(StatusCode::OK);
        assert_eq!(seen["warning"], json!(null));

        let entry = format!("/api/gate/watch-list/{}", id(&entry));
        c.delete(&c.gate, &entry)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        c.delete(&c.admin, &entry).await;
        let seen = c.get(&c.gate, &uri).await.data(StatusCode::OK);
        assert_eq!(seen["warning"], json!(null));
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn the_gate_knows_who_comes_today(db: DbPool) {
        let c = Community::new(db).await;
        let pass = |name: &str, from: i64, weekly: Value| {
            json!({
                "householdId": c.a101, "kind": "guest", "visitorName": name, "people": 3,
                "validFrom": c.at(from), "validUntil": c.at(from + 3 * 24 * 60),
                "weekly": weekly,
            })
        };
        // It is Monday 09:30.
        let hours = |day: &str, to: &str| json!({ "days": [day], "from": "08:00:00", "to": to });
        for body in [
            pass("Meera", 0, json!(null)),
            pass("Tomorrow", 24 * 60, json!(null)),
            pass("Cook", 0, hours("monday", "11:00:00")),
            pass("Too late", 0, hours("monday", "09:00:00")),
            pass("Tuesdays", 0, hours("tuesday", "11:00:00")),
        ] {
            c.post(&c.asha, "/api/passes", body)
                .await
                .data(StatusCode::CREATED);
        }
        let expected = async || c.get(&c.gate, "/api/passes/expected").await.items();
        let names = |found: &[Value]| -> Vec<String> {
            found
                .iter()
                .map(|visitor| text(&visitor["pass"], "visitorName"))
                .collect()
        };
        let found = expected().await;
        assert_eq!(names(&found), ["Cook", "Meera"]);
        assert!(found[1]["pass"]["code"].is_null());

        let admit = json!({ "passId": found[1]["pass"]["id"] });
        let admitted = c.post(&c.gate, "/api/passes/admit", admit.clone()).await;
        assert_eq!(admitted.data(StatusCode::OK)["allowed"], true);
        let twice = c.post(&c.gate, "/api/passes/admit", admit).await;
        assert_eq!(twice.data(StatusCode::OK)["refusal"], "used");
        assert_eq!(expected().await[1]["arrivedAt"], json!(c.at(0)));
        assert_eq!(c.get(&c.gate, "/api/visits").await.items()[0]["people"], 3);
        let summary = c
            .get(&c.gate, "/api/gate/summary")
            .await
            .data(StatusCode::OK);
        assert_eq!(summary["expected"], 1);

        for uri in ["/api/passes/expected", "/api/gate/summary"] {
            c.get(&c.asha, uri)
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
    }
}
