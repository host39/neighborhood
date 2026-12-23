//! What a person is told about.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::gate::VisitorRequestStatus;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Announcement,
    /// A post by a neighbor the caller follows.
    Post,
    /// Somebody waits at the gate.
    VisitorRequest,
    /// The help desk answered the caller's ticket. For the help desk, a resident opened one or
    /// opened it again, or one was assigned to the caller.
    Ticket,
    Bill,
    /// A bill is still unpaid.
    BillReminder,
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

/// What `/api/events` streams, one in each event's `data`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum LiveEvent {
    /// The caller has a new notification.
    Notification { notification: NotificationResponse },
    /// For gate staff: a resident answered for a visitor. `status` is `approved`,
    /// `left_at_gate` or `denied`.
    VisitorAnswer {
        request_id: Uuid,
        status: VisitorRequestStatus,
    },
    /// The caller has a new message with this neighbor, received or sent from another device.
    Message { user_id: Uuid },
}

/// Without `ids`, every notification is marked as read.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ReadNotificationsRequest {
    pub ids: Option<Vec<Uuid>>,
}
