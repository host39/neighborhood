//! Passes, visitors who wait at the gate, and visits.

use jiff::Timestamp;
use jiff::civil::Time;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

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
    pub valid_from: Timestamp,
    pub valid_until: Timestamp,
    pub weekly: Option<WeeklyHours>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct PassCodeRequest {
    pub code: String,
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
    /// `null` when the code is unknown.
    pub pass: Option<GatePassResponse>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum VisitorRequestStatus {
    Pending,
    Approved,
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
    pub kind: VisitorKind,
    pub visitor_name: String,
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
    pub visitor_name: String,
    pub note: Option<String>,
    pub status: VisitorRequestStatus,
    /// Read it at `GET /api/visitor-requests/{id}/photo`.
    pub has_photo: bool,
    pub created_at: Timestamp,
    pub decided_at: Option<Timestamp>,
    pub decided_by: Option<Uuid>,
    pub admitted_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct DecideVisitorRequest {
    pub approved: bool,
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
    pub admitted_by: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub entered_at: Timestamp,
}
