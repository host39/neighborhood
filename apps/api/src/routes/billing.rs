//! Maintenance rates, bills and payments.

use axum::extract::State;
use axum::http::StatusCode;
use jiff::civil::Date;
use neighborhood_contracts::{
    BillResponse, BillStanding, BillingSummaryResponse, BillingTerms, BillsPreviewResponse,
    DetailsResponse, ExtraChargeRequest, ExtraChargeResponse, IssueBillsRequest,
    IssueBillsResponse, ListResponse, RateResponse, RecordPaymentRequest, SetRateRequest,
    VoidBillRequest,
};
use neighborhood_core::{Bill, Month, Standing, Terms};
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
        .routes(routes!(terms, set_terms))
        .routes(routes!(charges, add_charge))
        .routes(routes!(update_charge, delete_charge))
        .routes(routes!(summary))
        .routes(routes!(preview))
        .routes(routes!(issue))
        .routes(routes!(list))
        .routes(routes!(get))
        .routes(routes!(void))
        .routes(routes!(pay, unpay))
        .routes(routes!(remind))
}

fn bill(state: &AppState, bill: Bill) -> Details<BillResponse> {
    details(convert::bill(bill, state.billing.today()))
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct BillsFilter {
    household_id: Option<Uuid>,
    /// `YYYY-MM`.
    month: Option<String>,
    standing: Option<BillStanding>,
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SummaryFilter {
    /// `YYYY-MM`, this month when left out.
    month: Option<String>,
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct PreviewFilter {
    /// `YYYY-MM`.
    month: String,
    /// Left out, the terms decide.
    #[param(value_type = Option<String>, format = Date)]
    due_on: Option<Date>,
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

/// Administrators and the committee.
#[utoipa::path(
    get,
    path = "/billing/terms",
    operation_id = "billing_terms",
    tag = "billing",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "When new bills are due and what being late costs", body = DetailsResponse<BillingTerms>), Failures)
)]
pub async fn terms(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<Details<BillingTerms>, HttpError> {
    let terms = state.billing.terms(&caller).await?;
    Ok(details(convert::terms(terms)))
}

/// Administrators only. Bills issued before keep their due date and late fee.
#[utoipa::path(
    put,
    path = "/billing/terms",
    operation_id = "billing_set_terms",
    tag = "billing",
    security(("bearerAuth" = [])),
    request_body = BillingTerms,
    responses((status = OK, description = "The terms of new bills", body = DetailsResponse<BillingTerms>), Failures)
)]
pub async fn set_terms(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<BillingTerms>,
) -> Result<Details<BillingTerms>, HttpError> {
    let terms = Terms::new(body.due_day, body.late_fee, body.reminder_days)?;
    let terms = state.billing.set_terms(&caller, terms).await?;
    Ok(details(convert::terms(terms)))
}

/// Administrators and the committee.
#[utoipa::path(
    get,
    path = "/billing/charges",
    operation_id = "billing_charges",
    tag = "billing",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "What new bills have on top of the maintenance", body = ListResponse<ExtraChargeResponse>), Failures)
)]
pub async fn charges(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<List<ExtraChargeResponse>, HttpError> {
    let charges = state.billing.charges(&caller).await?;
    Ok(whole(charges, convert::charge))
}

/// Administrators only.
#[utoipa::path(
    post,
    path = "/billing/charges",
    operation_id = "billing_add_charge",
    tag = "billing",
    security(("bearerAuth" = [])),
    request_body = ExtraChargeRequest,
    responses((status = CREATED, description = "The new charge", body = DetailsResponse<ExtraChargeResponse>), Failures)
)]
pub async fn add_charge(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<ExtraChargeRequest>,
) -> Result<(StatusCode, Details<ExtraChargeResponse>), HttpError> {
    let basis = convert::to_charge_basis(body.basis);
    let charge = state
        .billing
        .add_charge(&caller, &body.name, basis, body.price)
        .await?;
    Ok((StatusCode::CREATED, details(convert::charge(charge))))
}

/// Administrators only. Bills issued before keep the charge as it was.
#[utoipa::path(
    put,
    path = "/billing/charges/{id}",
    operation_id = "billing_update_charge",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = ExtraChargeRequest,
    responses((status = OK, description = "The changed charge", body = DetailsResponse<ExtraChargeResponse>), Failures)
)]
pub async fn update_charge(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<ExtraChargeRequest>,
) -> Result<Details<ExtraChargeResponse>, HttpError> {
    let basis = convert::to_charge_basis(body.basis);
    let charge = state
        .billing
        .update_charge(&caller, id, &body.name, basis, body.price)
        .await?;
    Ok(details(convert::charge(charge)))
}

/// Administrators only. Bills issued before keep the charge.
#[utoipa::path(
    delete,
    path = "/billing/charges/{id}",
    operation_id = "billing_delete_charge",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "New bills no longer have it"), Failures)
)]
pub async fn delete_charge(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.billing.delete_charge(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Administrators and the committee. `null` before the first rate.
#[utoipa::path(
    get,
    path = "/billing/summary",
    operation_id = "billing_summary",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(SummaryFilter),
    responses((status = OK, description = "The money of the community at a glance", body = DetailsResponse<Option<BillingSummaryResponse>>), Failures)
)]
pub async fn summary(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<SummaryFilter>,
) -> Result<Details<Option<BillingSummaryResponse>>, HttpError> {
    let month = filter.month.map(|month| month.parse()).transpose()?;
    let summary = state.billing.summary(&caller, month).await?;
    Ok(details(summary.map(convert::billing_summary)))
}

/// Administrators only. Changes nothing.
#[utoipa::path(
    get,
    path = "/bills/preview",
    operation_id = "billing_preview",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(PreviewFilter),
    responses((status = OK, description = "What issuing would do now", body = DetailsResponse<BillsPreviewResponse>), Failures)
)]
pub async fn preview(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<PreviewFilter>,
) -> Result<Details<BillsPreviewResponse>, HttpError> {
    let month: Month = filter.month.parse()?;
    let preview = state.billing.preview(&caller, month, filter.due_on).await?;
    Ok(details(convert::preview(preview)))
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
    let summary = state.billing.issue(&caller, month, body.due_on).await?;
    Ok(details(IssueBillsResponse {
        issued: summary.issued,
        amount: summary.amount,
    }))
}

/// The committee sees every bill, residents those of their households.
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
    let today = state.billing.today();
    let standing = filter.standing.map(|standing| match standing {
        BillStanding::Unpaid => Standing::Unpaid,
        BillStanding::Overdue => Standing::Overdue(today),
        BillStanding::Paid => Standing::Paid,
    });
    let found = state
        .billing
        .list(
            &caller,
            filter.household_id,
            month,
            standing,
            paging.options()?,
        )
        .await?;
    Ok(page(found, |bill| convert::bill(bill, today)))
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
    let found = state.billing.get(&caller, id).await?;
    Ok(bill(&state, found))
}

/// Administrators only, for an unpaid bill. The next run of issuing makes a new one for the month.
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
    let found = state.billing.void(&caller, id, &body.reason).await?;
    Ok(bill(&state, found))
}

/// Administrators only. Notes down that the household paid; no money moves.
#[utoipa::path(
    put,
    path = "/bills/{id}/payment",
    operation_id = "billing_pay",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    request_body = RecordPaymentRequest,
    responses((status = OK, description = "The paid bill", body = DetailsResponse<BillResponse>), Failures)
)]
pub async fn pay(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(body): JsonBody<RecordPaymentRequest>,
) -> Result<Details<BillResponse>, HttpError> {
    let found = state
        .billing
        .pay(
            &caller,
            id,
            body.paid_on,
            convert::to_payment_method(body.method),
            body.waive_late_fee.unwrap_or_default(),
        )
        .await?;
    Ok(bill(&state, found))
}

/// Administrators only. Takes back a payment that was noted down by mistake.
#[utoipa::path(
    delete,
    path = "/bills/{id}/payment",
    operation_id = "billing_unpay",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The unpaid bill", body = DetailsResponse<BillResponse>), Failures)
)]
pub async fn unpay(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<BillResponse>, HttpError> {
    let found = state.billing.unpay(&caller, id).await?;
    Ok(bill(&state, found))
}

/// Administrators only. Tells the household that the bill is unpaid, once a day at most.
#[utoipa::path(
    post,
    path = "/bills/{id}/reminder",
    operation_id = "billing_remind",
    tag = "billing",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = OK, description = "The bill", body = DetailsResponse<BillResponse>), Failures)
)]
pub async fn remind(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<BillResponse>, HttpError> {
    let found = state.billing.remind(&caller, id).await?;
    Ok(bill(&state, found))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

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
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "BILL_CLOSED");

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

    /// Sets a rate of 1.00 and issues December's bills.
    async fn issued(c: &Community) -> Value {
        let rate = json!({ "price": 100, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-12", Some(rate)).await;
        c.post(&c.admin, "/api/bills/issue", json!({ "month": "2026-12" }))
            .await
            .data(StatusCode::OK);
        c.get(&c.asha, "/api/bills").await.items().remove(0)
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn terms_and_charges_make_up_new_bills(db: DbPool) {
        let c = Community::new(db).await;
        let terms = json!({ "dueDay": 5, "lateFee": 20_000, "reminderDays": 3 });
        c.put(&c.admin, "/api/billing/terms", Some(terms.clone()))
            .await
            .data(StatusCode::OK);
        let charge = |name: &str, basis: &str, price: u32| json!({ "name": name, "basis": basis, "price": price });
        let charges = "/api/billing/charges";
        let water = c
            .post(&c.admin, charges, charge("Water", "home", 300))
            .await;
        let water = format!("{charges}/{}", id(&water.data(StatusCode::CREATED)));
        c.put(&c.admin, &water, Some(charge("Water", "home", 400)))
            .await
            .data(StatusCode::OK);
        c.post(&c.admin, charges, charge("Fund", "area", 50))
            .await
            .data(StatusCode::CREATED);
        let rate = json!({ "price": 100, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-12", Some(rate)).await;

        let preview = c.get(&c.admin, "/api/bills/preview?month=2026-12").await;
        let (large, small) = (1_200 * 150 + 400, 850 * 150 + 400);
        assert_eq!(
            preview.data(StatusCode::OK),
            json!({
                "homes": 2,
                "amount": large + small,
                "smallest": small,
                "largest": large,
                "currency": "INR",
                "dueOn": "2027-01-05",
            })
        );
        let bill = issued(&c).await;
        assert_eq!(bill["amount"], large);
        assert_eq!(bill["dueOn"], "2027-01-05");
        assert_eq!(bill["lateFee"], 20_000);
        assert_eq!(
            bill["charges"],
            json!([{ "name": "Water", "amount": 400 }, { "name": "Fund", "amount": 60_000 }])
        );
        assert_eq!(
            c.delete(&c.admin, &water).await.status,
            StatusCode::NO_CONTENT
        );
        let kept = c.get(&c.asha, "/api/bills").await.items().remove(0);
        assert_eq!(kept["charges"], bill["charges"]);

        for person in [&c.asha, &c.gate] {
            c.put(person, "/api/billing/terms", Some(terms.clone()))
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
            for uri in ["/api/billing/terms", charges, "/api/billing/summary"] {
                c.get(person, uri)
                    .await
                    .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
            }
        }
        let past = json!({ "month": "2026-12", "dueOn": "2026-12-20" });
        c.post(&c.admin, "/api/bills/issue", past)
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn the_office_marks_bills_as_paid(db: DbPool) {
        let c = Community::new(db).await;
        let terms = json!({ "dueDay": 10, "lateFee": 5_000, "reminderDays": 2 });
        c.put(&c.admin, "/api/billing/terms", Some(terms)).await;
        let bill = issued(&c).await;
        assert_eq!(
            (&bill["status"], &bill["owed"]),
            (&json!("due"), &json!(120_000))
        );
        c.clock.advance(22 * 24 * 60);
        let uri = format!("/api/bills/{}", id(&bill));
        let late = c.get(&c.asha, &uri).await.data(StatusCode::OK);
        assert_eq!(
            (&late["status"], &late["owed"]),
            (&json!("overdue"), &json!(125_000))
        );
        let overdue = c.get(&c.admin, "/api/bills?standing=overdue").await;
        assert_eq!(overdue.items().len(), 2);

        let payment = format!("{uri}/payment");
        let pay = |person, body| c.put(person, &payment, Some(body));
        pay(&c.asha, json!({ "method": "upi" }))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        pay(&c.admin, json!({ "method": "upi", "paidOn": "2027-02-01" }))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        let (one, two) = tokio::join!(
            pay(&c.admin, json!({ "method": "upi" })),
            pay(&c.admin, json!({ "method": "cash", "waiveLateFee": true }))
        );
        let mut statuses = [one.status, two.status];
        statuses.sort_unstable();
        assert_eq!(statuses, [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY]);
        c.post(
            &c.admin,
            &format!("{uri}/void"),
            json!({ "reason": "Wrong." }),
        )
        .await
        .refused(StatusCode::UNPROCESSABLE_ENTITY, "BILL_CLOSED");

        let open = c.delete(&c.admin, &payment).await.data(StatusCode::OK);
        assert_eq!(open["status"], "overdue");
        c.delete(&c.admin, &payment)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "BILL_NOT_PAID");
        let paid = pay(&c.admin, json!({ "method": "bank" })).await;
        let paid = paid.data(StatusCode::OK);
        assert_eq!(
            (&paid["status"], &paid["owed"]),
            (&json!("paid"), &json!(0))
        );
        assert_eq!(paid["payment"]["lateFee"], 5_000);
        assert_eq!(paid["payment"]["paidOn"], "2027-01-12");

        let summary = c.get(&c.admin, "/api/billing/summary?month=2026-12").await;
        assert_eq!(
            summary.data(StatusCode::OK),
            json!({
                "currency": "INR",
                "billed": 205_000,
                "collected": 125_000,
                "overdueHomes": 1,
                "overdueAmount": 90_000,
            })
        );
        let paid = c.get(&c.admin, "/api/bills?standing=paid").await.items();
        assert_eq!(paid.len(), 1);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn unpaid_bills_are_reminded_of(db: DbPool) {
        let c = Community::new(db).await;
        let bill = issued(&c).await;
        let uri = format!("/api/bills/{}", id(&bill));
        let reminder = format!("{uri}/reminder");
        let remind_due = async || c.state.billing.remind_due().await.expect("reminded");
        assert_eq!(remind_due().await, 0);

        c.post(&c.admin, &reminder, json!({}))
            .await
            .data(StatusCode::OK);
        assert_eq!(c.told(&c.arun).await, ["bill_reminder", "bill"]);
        c.post(&c.admin, &reminder, json!({}))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "REMINDED_ALREADY");
        c.post(&c.asha, &reminder, json!({}))
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");

        // 8 January: two days before the bills are due. Asha's household heard of it already.
        c.clock.advance(18 * 24 * 60);
        let (one, two) = tokio::join!(remind_due(), remind_due());
        assert_eq!(one + two, 1);
        assert_eq!(c.told(&c.ravi).await, ["bill_reminder", "bill"]);
        assert_eq!(c.told(&c.asha).await.len(), 2);
        assert_eq!(remind_due().await, 0);
    }
}
