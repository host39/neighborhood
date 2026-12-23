//! Maintenance rates and bills. Money is in the smallest unit of its currency (paise, cents).

use jiff::Timestamp;
use jiff::civil::Date;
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
    pub charges: Vec<BillLineResponse>,
    /// `area` times `price`, and the charges.
    pub amount: u64,
    #[schema(value_type = String, format = Date)]
    pub due_on: Date,
    /// Owed on top once `dueOn` has passed.
    pub late_fee: u64,
    pub status: BillStatus,
    /// What the household still has to pay, with the late fee when it is overdue.
    pub owed: u64,
    pub issued_at: Timestamp,
    /// When the household was last reminded.
    pub reminded_at: Option<Timestamp>,
    pub payment: Option<PaymentResponse>,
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
    /// Left out, the terms decide.
    #[schema(value_type = Option<String>, format = Date)]
    pub due_on: Option<Date>,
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

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum BillStatus {
    Due,
    Overdue,
    Paid,
    /// Withdrawn.
    Void,
}

/// Which bills a list shows by what is owed on them.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum BillStanding {
    Unpaid,
    /// Unpaid and past the due date.
    Overdue,
    Paid,
}

/// An extra charge as it was when the bill was issued.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BillLineResponse {
    pub name: String,
    pub amount: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Upi,
    Bank,
    Cash,
    Cheque,
    Other,
}

/// What an administrator noted down when the household paid.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PaymentResponse {
    #[schema(value_type = String, format = Date)]
    pub paid_on: Date,
    pub method: PaymentMethod,
    /// The late fee it included.
    pub late_fee: u64,
    pub recorded_at: Timestamp,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct RecordPaymentRequest {
    /// Today when left out.
    #[schema(value_type = Option<String>, format = Date)]
    pub paid_on: Option<Date>,
    pub method: PaymentMethod,
    /// Asks for no late fee, although the payment was late.
    pub waive_late_fee: Option<bool>,
}

/// When new bills are due and what being late costs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct BillingTerms {
    /// Day of the month, 1 to 28.
    pub due_day: u8,
    /// Owed once the due date has passed. 0 is none.
    pub late_fee: u64,
    /// Days before the due date that a household is reminded of an unpaid bill. 0 is never.
    pub reminder_days: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ChargeBasis {
    /// Every household pays the same.
    Home,
    /// For each square foot.
    Area,
}

/// Something every new bill has on top of the maintenance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ExtraChargeResponse {
    pub id: Uuid,
    pub name: String,
    pub basis: ChargeBasis,
    /// In the smallest unit of the rate's currency.
    pub price: u32,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ExtraChargeRequest {
    pub name: String,
    pub basis: ChargeBasis,
    pub price: u32,
}

/// What issuing the bills of a month would do now.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BillsPreviewResponse {
    pub homes: u32,
    pub amount: u64,
    pub smallest: u64,
    pub largest: u64,
    pub currency: String,
    #[schema(value_type = String, format = Date)]
    pub due_on: Date,
}

/// The money of the community at a glance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BillingSummaryResponse {
    pub currency: String,
    /// The bills of the month.
    pub billed: u64,
    /// What was paid on them, with late fees.
    pub collected: u64,
    /// Homes with an overdue bill of any month.
    pub overdue_homes: u32,
    pub overdue_amount: u64,
}
