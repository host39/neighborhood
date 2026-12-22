//! Maintenance rates and bills. Money is in the smallest unit of its currency (paise, cents).

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RateResponse {
    /// The first month it applies to, as `YYYY-MM`.
    pub month: String,
    /// Price of a square foot.
    pub price: u32,
    /// ISO 4217 code.
    pub currency: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SetRateRequest {
    /// Price of a square foot in the smallest unit of `currency`.
    pub price: u32,
    /// ISO 4217 code, for example `INR`.
    pub currency: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BillResponse {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    /// `YYYY-MM`.
    pub month: String,
    /// Square feet when the bill was issued.
    pub area: u32,
    /// Price of a square foot when the bill was issued.
    pub price: u32,
    pub currency: String,
    /// `area` times `price`.
    pub amount: u64,
    pub issued_at: Timestamp,
    /// Set means the bill was withdrawn and nothing is owed on it.
    pub voided_at: Option<Timestamp>,
    pub void_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct IssueBillsRequest {
    /// `YYYY-MM`.
    pub month: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct IssueBillsResponse {
    /// Bills this run made. Households with a standing bill for the month are left alone.
    pub issued: u32,
    /// Their sum.
    pub amount: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct VoidBillRequest {
    pub reason: String,
}
