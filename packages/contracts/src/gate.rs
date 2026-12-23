//! Passes, visitors who wait at the gate, and visits.

use jiff::Timestamp;
use jiff::civil::Time;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::households::Relation;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum VisitorKind {
    Guest,
    Delivery,
    Cab,
    /// Regular help: a cleaner, a cook, a nurse.
    Help,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// Days and hours a recurring pass works, in the community's time zone. When `to` is not after
/// `from`, the hours run past midnight and belong to the day they start on.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct WeeklyHours {
    pub days: Vec<Weekday>,
    #[schema(value_type = String, example = "08:00:00")]
    pub from: Time,
    #[schema(value_type = String, example = "11:30:00")]
    pub to: Time,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct CreatePassRequest {
    pub household_id: Uuid,
    pub kind: VisitorKind,
    pub visitor_name: String,
    /// How many come, from 1 to 20. One when left out.
    pub people: Option<u8>,
    /// The number plate, for a cab.
    pub vehicle: Option<String>,
    pub valid_from: Timestamp,
    pub valid_until: Timestamp,
    /// Makes the pass recurring. Without it, the pass lets one visit in.
    pub weekly: Option<WeeklyHours>,
}

/// A pass as the household that made it sees it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PassResponse {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub created_by: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub people: u8,
    pub vehicle: Option<String>,
    /// What the visitor shows or says at the gate.
    pub code: String,
    pub valid_from: Timestamp,
    pub valid_until: Timestamp,
    pub weekly: Option<WeeklyHours>,
    pub created_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    /// When somebody first came in with it.
    pub used_at: Option<Timestamp>,
}

/// A pass as gate staff see it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GatePassResponse {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub people: u8,
    pub vehicle: Option<String>,
    pub valid_from: Timestamp,
    pub valid_until: Timestamp,
    pub weekly: Option<WeeklyHours>,
}

/// Somebody with a pass for today.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ExpectedVisitorResponse {
    pub pass: GatePassResponse,
    /// When they last came in today.
    pub arrived_at: Option<Timestamp>,
    /// Why the visitor is on the watch list.
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct PassCodeRequest {
    pub code: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct AdmitPassRequest {
    /// What the visitor shows or says.
    pub code: Option<String>,
    /// A pass from the list of expected visitors, in place of the code.
    pub pass_id: Option<Uuid>,
    /// Where they come in.
    pub gate_id: Option<Uuid>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PassRefusal {
    /// No pass has this code.
    Unknown,
    /// Revoked, or its household or the person who made it left.
    Revoked,
    TooEarly,
    Expired,
    OutsideHours,
    /// It let its one visit in already.
    Used,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PassCheckResponse {
    pub allowed: bool,
    /// Why not. `null` when `allowed`.
    pub refusal: Option<PassRefusal>,
    /// Why the visitor is on the watch list. It does not refuse them.
    pub warning: Option<String>,
    /// `null` when the code is unknown.
    pub pass: Option<GatePassResponse>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum VisitorAnswer {
    LetIn,
    /// Only for deliveries, and only while the gate rules allow it.
    LeaveAtGate,
    Deny,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum VisitorRequestStatus {
    Pending,
    Approved,
    /// The gate took the delivery.
    LeftAtGate,
    Denied,
    /// Nobody answered in time, or the visitor did not come in soon enough after the approval.
    Expired,
    Admitted,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct CreateVisitorRequest {
    pub household_id: Uuid,
    /// Where they wait.
    pub gate_id: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct VisitorRequestResponse {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub kind: VisitorKind,
    pub gate_id: Option<Uuid>,
    pub visitor_name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
    pub status: VisitorRequestStatus,
    /// Read it at `GET /api/visitor-requests/{id}/photo`.
    pub has_photo: bool,
    pub created_at: Timestamp,
    pub decided_at: Option<Timestamp>,
    pub decided_by: Option<Uuid>,
    /// What the person who answered was to the home then.
    pub answered_as: Option<Relation>,
    pub admitted_at: Option<Timestamp>,
    /// When the gate last asked again.
    pub rung_at: Option<Timestamp>,
    /// For gate staff while the request waits: when they may ask again.
    pub ring_from: Option<Timestamp>,
    /// For gate staff: why the visitor is on the watch list.
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct DecideVisitorRequest {
    pub answer: VisitorAnswer,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct VisitResponse {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    /// The pass they came in with, or else the approved request.
    pub pass_id: Option<Uuid>,
    pub request_id: Option<Uuid>,
    pub gate_id: Option<Uuid>,
    pub admitted_by: Option<Uuid>,
    /// As what a resident let them in. `null` for a pass.
    pub answered_as: Option<Relation>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub people: u8,
    pub entered_at: Timestamp,
    /// When the gate saw them leave.
    pub left_at: Option<Timestamp>,
}

/// The gate today.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GateSummaryResponse {
    /// Visits of the last 24 hours without a note that they left.
    pub inside: u64,
    pub waiting: u64,
    pub denied: u64,
    /// Visitors with a pass for today who did not come yet.
    pub expected: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GateResponse {
    pub id: Uuid,
    pub name: String,
    pub created_at: Timestamp,
    /// Nobody works there any more.
    pub closed_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct CreateGateRequest {
    pub name: String,
}

/// Fields left out stay as they are.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct UpdateGateRequest {
    pub name: Option<String>,
    pub closed: Option<bool>,
}

/// How the gate asks residents, read and set as a whole.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GateRules {
    /// Minutes without an answer before the gate rings again, from 1 to 10.
    pub call_after: u8,
    /// Owners who live elsewhere are asked about visitors too.
    pub ask_absent_owners: bool,
    /// Residents can have a delivery left at the gate.
    pub leave_at_gate: bool,
}

/// Somebody the gate should be careful with.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct WatchEntryResponse {
    pub id: Uuid,
    pub name: String,
    pub phone: Option<String>,
    pub reason: String,
    pub added_by: Option<Uuid>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct WatchRequest {
    pub name: String,
    pub phone: Option<String>,
    /// What gate staff read.
    pub reason: String,
}
