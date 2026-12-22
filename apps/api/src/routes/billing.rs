//! Maintenance rates and bills.

use axum::extract::State;
use neighborhood_contracts::{
    BillResponse, DetailsResponse, IssueBillsRequest, IssueBillsResponse, ListResponse,
    RateResponse, SetRateRequest, VoidBillRequest,
};
use neighborhood_core::Month;
use neighborhood_middleware::{HttpError, JsonBody, PathParams, QueryParams};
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
        .routes(routes!(rates))
        .routes(routes!(set_rate))
        .routes(routes!(issue))
        .routes(routes!(list))
        .routes(routes!(get))
        .routes(routes!(void))
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct BillsFilter {
    household_id: Option<Uuid>,
    /// `YYYY-MM`.
    month: Option<String>,
}

#[utoipa::path(
    get,
    path = "/rates",
    operation_id = "billing_rates",
    tag = "billing",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Every rate, the latest first", body = ListResponse<RateResponse>), Failures)
)]
pub async fn rates(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<List<RateResponse>, HttpError> {
    Ok(whole(state.billing.rates(&caller).await?, convert::rate))
}

/// Administrators only. Bills issued before keep the rate they were made with.
#[utoipa::path(
    put,
    path = "/rates/{month}",
    operation_id = "billing_set_rate",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("month" = String, Path, description = "`YYYY-MM`")),
    request_body = SetRateRequest,
    responses((status = OK, description = "The rate from this month on", body = DetailsResponse<RateResponse>), Failures)
)]
pub async fn set_rate(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(month): PathParams<String>,
    JsonBody(body): JsonBody<SetRateRequest>,
) -> Result<Details<RateResponse>, HttpError> {
    let month: Month = month.parse()?;
    let rate = state
        .billing
        .set_rate(&caller, month, body.price, &body.currency)
        .await?;
    Ok(details(convert::rate(rate)))
}

/// Administrators only. Bills every household that has no standing bill for the month, so it is
/// safe to run again.
#[utoipa::path(
    post,
    path = "/bills/issue",
    operation_id = "billing_issue",
    tag = "billing",
    security(("bearerAuth" = [])),
    request_body = IssueBillsRequest,
    responses((status = OK, description = "What this run made", body = DetailsResponse<IssueBillsResponse>), Failures)
)]
pub async fn issue(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<IssueBillsRequest>,
) -> Result<Details<IssueBillsResponse>, HttpError> {
    let month: Month = body.month.parse()?;
    let summary = state.billing.issue(&caller, month).await?;
    Ok(details(IssueBillsResponse {
        issued: summary.issued,
        amount: summary.amount,
    }))
}

/// Administrators see every bill, residents those of their households.
#[utoipa::path(
    get,
    path = "/bills",
    operation_id = "billing_list",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(BillsFilter, Page),
    responses((status = OK, description = "Bills, the latest month first", body = ListResponse<BillResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<BillsFilter>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<BillResponse>, HttpError> {
    let month = filter.month.map(|month| month.parse()).transpose()?;
    let found = state
        .billing
        .list(&caller, filter.household_id, month, paging.options()?)
        .await?;
    Ok(page(found, convert::bill))
}

#[utoipa::path(
    get,
    path = "/bills/{id}",
    operation_id = "billing_get",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The bill", body = DetailsResponse<BillResponse>), Failures)
)]
pub async fn get(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<BillResponse>, HttpError> {
    let bill = state.billing.get(&caller, id).await?;
    Ok(details(convert::bill(bill)))
}

/// Administrators only. The next run of issuing makes a new bill for the month.
#[utoipa::path(
    post,
    path = "/bills/{id}/void",
    operation_id = "billing_void",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = VoidBillRequest,
    responses((status = OK, description = "The withdrawn bill", body = DetailsResponse<BillResponse>), Failures)
)]
pub async fn void(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<VoidBillRequest>,
) -> Result<Details<BillResponse>, HttpError> {
    let bill = state.billing.void(&caller, id, &body.reason).await?;
    Ok(details(convert::bill(bill)))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::json;

    use crate::helpers::testing::{Community, id};

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn bills_every_household_for_its_area_once(db: DbPool) {
        let c = Community::new(db).await;
        let issue = json!({ "month": "2026-12" });
        c.post(&c.admin, "/api/bills/issue", issue.clone())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "RATE_MISSING");
        let rate = json!({ "price": 325, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-11", Some(rate))
            .await
            .data(StatusCode::OK);

        let summary = c.post(&c.admin, "/api/bills/issue", issue.clone()).await;
        assert_eq!(
            summary.data(StatusCode::OK),
            json!({ "issued": 2, "amount": (1_200 + 850) * 325 })
        );
        let again = c.post(&c.admin, "/api/bills/issue", issue).await;
        assert_eq!(
            again.data(StatusCode::OK),
            json!({ "issued": 0, "amount": 0 })
        );

        let bills = c.get(&c.asha, "/api/bills").await.items();
        assert_eq!(bills.len(), 1);
        assert_eq!(bills[0]["householdLabel"], "A-101");
        assert_eq!(bills[0]["amount"], 390_000);
        assert_eq!(bills[0]["month"], "2026-12");
        assert_eq!(c.told(&c.asha).await, ["bill"]);
        assert_eq!(c.told(&c.arun).await, ["bill"]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn concurrent_runs_bill_nobody_twice(db: DbPool) {
        let c = Community::new(db).await;
        let rate = json!({ "price": 100, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-12", Some(rate))
            .await
            .data(StatusCode::OK);
        let issue = || c.post(&c.admin, "/api/bills/issue", json!({ "month": "2026-12" }));
        let (one, two, three) = tokio::join!(issue(), issue(), issue());
        let issued: u64 = [one, two, three]
            .into_iter()
            .filter_map(|response| response.data(StatusCode::OK)["issued"].as_u64())
            .sum();
        assert_eq!(issued, 2);
        assert_eq!(c.get(&c.admin, "/api/bills").await.items().len(), 2);
        assert_eq!(c.told(&c.ravi).await, ["bill"]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_bill_keeps_what_it_was_made_from_and_can_be_corrected(db: DbPool) {
        let c = Community::new(db).await;
        let rate = |price| Some(json!({ "price": price, "currency": "INR" }));
        let issue = || c.post(&c.admin, "/api/bills/issue", json!({ "month": "2026-12" }));
        c.put(&c.admin, "/api/rates/2026-12", rate(100)).await;
        issue().await.data(StatusCode::OK);
        let home = format!("/api/households/{}", c.b202);
        c.patch(&c.admin, &home, json!({ "area": 900 }))
            .await
            .data(StatusCode::OK);
        c.put(&c.admin, "/api/rates/2026-12", rate(200)).await;

        let bill = c.get(&c.ravi, "/api/bills").await.items().remove(0);
        assert_eq!(bill["area"], 850);
        assert_eq!(bill["amount"], 85_000);

        let uri = format!("/api/bills/{}/void", id(&bill));
        let reason = json!({ "reason": "The area was wrong." });
        c.post(&c.ravi, &uri, reason.clone())
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let void = c.post(&c.admin, &uri, reason.clone()).await;
        assert_eq!(
            void.data(StatusCode::OK)["voidReason"],
            "The area was wrong."
        );
        c.post(&c.admin, &uri, reason)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "BILL_VOID");

        issue().await.data(StatusCode::OK);
        let bills = c.get(&c.ravi, "/api/bills?month=2026-12").await.items();
        let mut amounts: Vec<u64> = bills
            .iter()
            .filter_map(|bill| bill["amount"].as_u64())
            .collect();
        amounts.sort_unstable();
        assert_eq!(amounts, [85_000, 180_000]);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_the_household_and_administrators_see_a_bill(db: DbPool) {
        let c = Community::new(db).await;
        let rate = json!({ "price": 100, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-12", Some(rate.clone()))
            .await;
        c.post(&c.admin, "/api/bills/issue", json!({ "month": "2026-12" }))
            .await
            .data(StatusCode::OK);
        let bill = c.get(&c.asha, "/api/bills").await.items().remove(0);
        let uri = format!("/api/bills/{}", id(&bill));
        c.get(&c.arun, &uri).await.data(StatusCode::OK);
        c.get(&c.admin, &uri).await.data(StatusCode::OK);
        for person in [&c.ravi, &c.gate, &c.newcomer] {
            c.get(person, &uri)
                .await
                .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        }
        let other = format!("/api/bills?householdId={}", c.a101);
        c.get(&c.ravi, &other)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
        c.get(&c.gate, "/api/bills")
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        for person in [&c.asha, &c.gate] {
            c.put(person, "/api/rates/2026-12", Some(rate.clone()))
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
            c.post(person, "/api/bills/issue", json!({ "month": "2026-12" }))
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        }
        c.put(&c.admin, "/api/rates/2026-13", Some(rate))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    }
}
