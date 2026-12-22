//! What a person is told about.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Announcement,
    /// A post by a neighbor the caller follows.
    Post,
    /// Somebody waits at the gate.
    VisitorRequest,
    Ticket,
    Bill,
    /// An administrator withdrew a slot the household had reserved.
    ReservationCancelled,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct NotificationResponse {
    pub id: Uuid,
    pub kind: NotificationKind,
    /// The post, visitor request, ticket, bill or reservation it is about.
    pub subject_id: Uuid,
    pub created_at: Timestamp,
    pub read_at: Option<Timestamp>,
}

/// Without `ids`, every notification is marked as read.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ReadNotificationsRequest {
    pub ids: Option<Vec<Uuid>>,
}
