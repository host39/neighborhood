//! Help-desk tickets.

use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Open,
    InProgress,
    /// For somebody outside: a vendor, a spare part.
    Waiting,
    Resolved,
    Closed,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum TicketCategory {
    Plumbing,
    Electrical,
    Lifts,
    Amenities,
    Cleaning,
    Security,
    Other,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TicketResponse {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub author_id: Uuid,
    /// `null` once the account is disabled.
    pub author_name: Option<String>,
    pub assignee_id: Option<Uuid>,
    pub assignee_name: Option<String>,
    pub category: TicketCategory,
    pub urgent: bool,
    pub title: String,
    pub body: String,
    pub status: TicketStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TicketDetailsResponse {
    pub ticket: TicketResponse,
    /// Oldest first.
    pub updates: Vec<TicketUpdateResponse>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TicketUpdateResponse {
    pub id: Uuid,
    /// `null` once the account is deleted.
    pub author_id: Option<Uuid>,
    pub author_name: Option<String>,
    /// Written by the help desk, rather than the person who raised the ticket.
    pub help_desk: bool,
    /// It was assigned to `assigneeId`, or to nobody.
    pub reassigned: bool,
    pub assignee_id: Option<Uuid>,
    pub assignee_name: Option<String>,
    pub urgent: Option<bool>,
    /// The status it moved the ticket to.
    pub status: Option<TicketStatus>,
    pub body: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct OpenTicketRequest {
    pub household_id: Uuid,
    pub category: TicketCategory,
    pub urgent: bool,
    pub title: String,
    pub body: String,
}

/// A reply, a new status, or for the committee another assignee or urgency.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct UpdateTicketRequest {
    pub status: Option<TicketStatus>,
    pub urgent: Option<bool>,
    /// `null` takes the ticket from whoever has it.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(test, ts(type = "string | null", optional))]
    pub assignee_id: Option<Option<Uuid>>,
    pub body: Option<String>,
}

/// Tells a field that is `null` from one that is left out.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<Uuid>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}
