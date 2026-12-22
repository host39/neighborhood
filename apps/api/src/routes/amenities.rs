//! Amenities, their slots, and reservations.

use axum::extract::State;
use axum::http::StatusCode;
use jiff::Timestamp;
use neighborhood_contracts::{
    AmenityResponse, CreateAmenityRequest, DetailsResponse, ListResponse, PublishSlotsRequest,
    ReservationResponse, ReserveSlotRequest, SlotResponse, UpdateAmenityRequest,
};
use neighborhood_core::{AmenityChange, NewSlot};
use neighborhood_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, List, details, page, whole};
use crate::routes::input::{Archived, Failures, Page};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list, create))
        .routes(routes!(update))
        .routes(routes!(slots, publish))
        .routes(routes!(withdraw))
        .routes(routes!(reserve))
        .routes(routes!(reservations))
        .routes(routes!(cancel))
}

#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SlotRange {
    from: Timestamp,
    /// At most 62 days after `from`.
    to: Timestamp,
}

#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReservationsFilter {
    /// Only reservations that stand and are not over.
    #[serde(default)]
    upcoming: bool,
}

#[utoipa::path(
    get,
    path = "/amenities",
    operation_id = "amenities_list",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(Archived, Page),
    responses((status = OK, description = "Amenities by name", body = ListResponse<AmenityResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<Archived>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<AmenityResponse>, HttpError> {
    let found = state
        .amenities
        .list(&caller, filter.archived, paging.options()?)
        .await?;
    Ok(page(found, convert::amenity))
}

/// Administrators only.
#[utoipa::path(
    post,
    path = "/amenities",
    operation_id = "amenities_create",
    tag = "amenities",
    security(("bearerAuth" = [])),
    request_body = CreateAmenityRequest,
    responses((status = CREATED, description = "The new amenity", body = DetailsResponse<AmenityResponse>), Failures)
)]
pub async fn create(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<CreateAmenityRequest>,
) -> Result<(StatusCode, Details<AmenityResponse>), HttpError> {
    let created = state
        .amenities
        .create(&caller, &body.name, body.description.as_deref())
        .await?;
    Ok((StatusCode::CREATED, details(convert::amenity(created))))
}

/// Administrators only. An archived amenity takes no new reservations.
#[utoipa::path(
    patch,
    path = "/amenities/{id}",
    operation_id = "amenities_update",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = UpdateAmenityRequest,
    responses((status = OK, description = "The changed amenity", body = DetailsResponse<AmenityResponse>), Failures)
)]
pub async fn update(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<UpdateAmenityRequest>,
) -> Result<Details<AmenityResponse>, HttpError> {
    let change = AmenityChange {
        name: body.name,
        description: body.description,
        archived: body.archived,
    };
    let updated = state.amenities.update(&caller, id, change).await?;
    Ok(details(convert::amenity(updated)))
}

#[utoipa::path(
    get,
    path = "/amenities/{id}/slots",
    operation_id = "amenities_slots",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path), SlotRange),
    responses((status = OK, description = "Slots by time", body = ListResponse<SlotResponse>), Failures)
)]
pub async fn slots(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    QueryParams(range): QueryParams<SlotRange>,
) -> Result<List<SlotResponse>, HttpError> {
    let found = state
        .amenities
        .slots(&caller, id, range.from, range.to)
        .await?;
    Ok(whole(found, convert::slot))
}

/// Administrators only. Publishes all of the slots or none.
#[utoipa::path(
    post,
    path = "/amenities/{id}/slots",
    operation_id = "amenities_publish",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = PublishSlotsRequest,
    responses((status = CREATED, description = "The new slots", body = ListResponse<SlotResponse>), Failures)
)]
pub async fn publish(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<PublishSlotsRequest>,
) -> Result<(StatusCode, List<SlotResponse>), HttpError> {
    let slots = body
        .slots
        .into_iter()
        .map(|slot| NewSlot {
            starts_at: slot.starts_at,
            ends_at: slot.ends_at,
            capacity: slot.capacity,
        })
        .collect();
    let published = state.amenities.publish(&caller, id, slots).await?;
    Ok((StatusCode::CREATED, whole(published, convert::new_slot)))
}

/// Administrators only. Cancels the reservations of the slot and tells those households.
#[utoipa::path(
    delete,
    path = "/slots/{id}",
    operation_id = "amenities_withdraw",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The slot is gone"), Failures)
)]
pub async fn withdraw(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.amenities.withdraw(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// For one of the caller's households, once for each slot.
#[utoipa::path(
    post,
    path = "/slots/{id}/reservations",
    operation_id = "amenities_reserve",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = ReserveSlotRequest,
    responses((status = CREATED, description = "The reservation", body = DetailsResponse<ReservationResponse>), Failures)
)]
pub async fn reserve(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<ReserveSlotRequest>,
) -> Result<(StatusCode, Details<ReservationResponse>), HttpError> {
    let reserved = state
        .amenities
        .reserve(&caller, id, body.household_id)
        .await?;
    Ok((StatusCode::CREATED, details(convert::reservation(reserved))))
}

/// Administrators see every reservation, residents those of their households.
#[utoipa::path(
    get,
    path = "/reservations",
    operation_id = "amenities_reservations",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(ReservationsFilter, Page),
    responses((status = OK, description = "Reservations: upcoming ones soonest first, or else the latest first", body = ListResponse<ReservationResponse>), Failures)
)]
pub async fn reservations(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<ReservationsFilter>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<ReservationResponse>, HttpError> {
    let found = state
        .amenities
        .reservations(&caller, filter.upcoming, paging.options()?)
        .await?;
    Ok(page(found, convert::reservation))
}

#[utoipa::path(
    delete,
    path = "/reservations/{id}",
    operation_id = "amenities_cancel",
    tag = "amenities",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The reservation is cancelled"), Failures)
)]
pub async fn cancel(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.amenities.cancel(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use crate::helpers::testing::{Community, id, request, send, text};

    /// A pool with slots from and to these minutes from now, each with its capacity.
    async fn slots(c: &Community, times: &[(i64, i64, u32)]) -> Vec<Value> {
        let body = json!({ "name": "Pool", "description": "Heated" });
        let pool = c.post(&c.admin, "/api/amenities", body).await;
        let uri = format!(
            "/api/amenities/{}/slots",
            id(&pool.data(StatusCode::CREATED))
        );
        let slots: Vec<Value> = times
            .iter()
            .map(|(from, to, capacity)| {
                json!({ "startsAt": c.at(*from), "endsAt": c.at(*to), "capacity": capacity })
            })
            .collect();
        let mut published = c.post(&c.admin, &uri, json!({ "slots": slots })).await;
        assert_eq!(published.status, StatusCode::CREATED, "{}", published.body);
        serde_json::from_value(published.body["items"].take()).expect("a list")
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn households_reserve_a_slot_until_it_is_full(db: DbPool) {
        let c = Community::new(db).await;
        let slot = slots(&c, &[(60, 120, 1)]).await.remove(0);
        let uri = format!("/api/slots/{}/reservations", id(&slot));
        let a101 = json!({ "householdId": c.a101 });
        let b202 = json!({ "householdId": c.b202 });

        let made = c.post(&c.asha, &uri, a101.clone()).await;
        let made = made.data(StatusCode::CREATED);
        assert_eq!(made["amenityName"], "Pool");
        c.post(&c.arun, &uri, a101.clone())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "SLOT_RESERVED");
        c.post(&c.ravi, &uri, b202.clone())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "SLOT_FULL");
        c.post(&c.ravi, &uri, a101)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");

        let list = format!(
            "/api/amenities/{}/slots?from={}&to={}",
            text(&slot, "amenityId"),
            c.at(0),
            c.at(600)
        );
        let seen = c.get(&c.arun, &list).await.items().remove(0);
        assert_eq!(seen["reserved"], 1);
        assert_eq!(seen["reservationId"], made["id"]);
        let seen = c.get(&c.ravi, &list).await.items().remove(0);
        assert_eq!(seen["reservationId"], json!(null));

        let cancel = format!("/api/reservations/{}", id(&made));
        c.delete(&c.ravi, &cancel)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        let cancelled = c.delete(&c.arun, &cancel).await;
        assert_eq!(cancelled.status, StatusCode::NO_CONTENT);
        c.delete(&c.arun, &cancel)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "RESERVATION_CANCELLED");
        c.post(&c.ravi, &uri, b202).await.data(StatusCode::CREATED);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn concurrent_requests_never_overbook(db: DbPool) {
        let c = Community::new(db).await;
        let slot = slots(&c, &[(60, 120, 3)]).await.remove(0);
        let uri = format!("/api/slots/{}/reservations", id(&slot));
        let mut homes = vec![c.a101, c.b202];
        for number in 0..8 {
            homes.push(c.household(&format!("C-{number}"), 500).await);
        }
        for home in &homes {
            let member = format!("/api/households/{home}/members/{}", c.asha.id);
            c.put(&c.admin, &member, None).await;
        }
        let requests: Vec<_> = homes
            .iter()
            .map(|home| {
                let (app, uri) = (c.app.clone(), uri.clone());
                let body = json!({ "householdId": home });
                let request = request(Method::POST, &uri, Some(&c.asha.token), Some(body));
                tokio::spawn(send(app, request))
            })
            .collect();
        let mut reserved = 0;
        for request in requests {
            let response = request.await.expect("no panic");
            if response.status == StatusCode::CREATED {
                reserved += 1;
            } else {
                response.refused(StatusCode::UNPROCESSABLE_ENTITY, "SLOT_FULL");
            }
        }
        assert_eq!(reserved, 3);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn one_household_cannot_race_itself_into_two_places(db: DbPool) {
        let c = Community::new(db).await;
        let slot = slots(&c, &[(60, 120, 5)]).await.remove(0);
        let uri = format!("/api/slots/{}/reservations", id(&slot));
        let body = json!({ "householdId": c.a101 });
        let (one, two) = tokio::join!(
            c.post(&c.asha, &uri, body.clone()),
            c.post(&c.arun, &uri, body)
        );
        let mut statuses = [one.status, two.status];
        statuses.sort_unstable();
        assert_eq!(
            statuses,
            [StatusCode::CREATED, StatusCode::UNPROCESSABLE_ENTITY]
        );
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn withdrawing_a_slot_cancels_and_tells(db: DbPool) {
        let c = Community::new(db).await;
        let mut published = slots(&c, &[(60, 120, 2), (120, 180, 2)]).await;
        let slot = published.remove(0);
        let uri = format!("/api/slots/{}/reservations", id(&slot));
        c.post(&c.asha, &uri, json!({ "householdId": c.a101 }))
            .await
            .data(StatusCode::CREATED);
        let withdraw = format!("/api/slots/{}", id(&slot));
        c.delete(&c.asha, &withdraw)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let withdrawn = c.delete(&c.admin, &withdraw).await;
        assert_eq!(withdrawn.status, StatusCode::NO_CONTENT);
        assert_eq!(c.told(&c.arun).await, ["reservation_cancelled"]);
        assert!(c.told(&c.ravi).await.is_empty());
        c.post(&c.ravi, &uri, json!({ "householdId": c.b202 }))
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        let upcoming = c.get(&c.asha, "/api/reservations?upcoming=true").await;
        assert!(upcoming.items().is_empty());
        let all = c.get(&c.admin, "/api/reservations").await.items();
        assert!(all[0]["cancelledAt"].is_string());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn slots_stay_apart_and_close_when_they_start(db: DbPool) {
        let c = Community::new(db).await;
        let slot = slots(&c, &[(60, 120, 2)]).await.remove(0);
        let publish = format!("/api/amenities/{}/slots", text(&slot, "amenityId"));
        let body = |from: i64, to: i64| json!({ "slots": [{ "startsAt": c.at(from), "endsAt": c.at(to), "capacity": 1 }] });
        c.post(&c.admin, &publish, body(119, 150))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "SLOT_OVERLAPS");
        c.post(&c.admin, &publish, body(-5, 30))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        c.post(&c.asha, &publish, body(200, 230))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let next = c.post(&c.admin, &publish, body(120, 150)).await;
        assert_eq!(next.status, StatusCode::CREATED);

        c.clock.advance(60);
        let uri = format!("/api/slots/{}/reservations", id(&slot));
        c.post(&c.asha, &uri, json!({ "householdId": c.a101 }))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "SLOT_STARTED");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn archived_amenities_are_hidden_from_residents(db: DbPool) {
        let c = Community::new(db).await;
        let slot = slots(&c, &[(60, 120, 2)]).await.remove(0);
        let uri = format!("/api/amenities/{}", text(&slot, "amenityId"));
        c.patch(
            &c.admin,
            &uri,
            json!({ "archived": true, "description": "" }),
        )
        .await
        .data(StatusCode::OK);
        assert!(
            c.get(&c.asha, "/api/amenities?archived=true")
                .await
                .items()
                .is_empty()
        );
        let all = c.get(&c.admin, "/api/amenities?archived=true").await;
        assert_eq!(all.items().len(), 1);
        let reserve = format!("/api/slots/{}/reservations", id(&slot));
        c.post(&c.asha, &reserve, json!({ "householdId": c.a101 }))
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    }
}
