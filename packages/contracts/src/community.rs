//! Neighbors, contact settings, messages and posts.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ContactSettingsResponse {
    /// Neighbors can write to the caller.
    pub messages: bool,
    /// Neighbors see the caller's phone number.
    pub calls: bool,
    /// The caller is told about announcements.
    pub announcements: bool,
    /// The caller is told about new and reopened tickets. Only matters for administrators.
    pub tickets: bool,
    pub phone: Option<String>,
}

/// Fields left out stay as they are. A blank phone number removes it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct UpdateContactSettingsRequest {
    pub messages: Option<bool>,
    pub calls: Option<bool>,
    pub announcements: Option<bool>,
    pub tickets: Option<bool>,
    pub phone: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct NeighborResponse {
    pub user_id: Uuid,
    pub name: String,
    /// Labels of their households.
    pub households: Vec<String>,
    pub accepts_messages: bool,
    /// Only when they show it to neighbors.
    pub phone: Option<String>,
    /// The caller blocked them.
    pub blocked: bool,
    /// The caller is told about their posts.
    pub followed: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub id: Uuid,
    pub sender_id: Uuid,
    pub recipient_id: Uuid,
    /// The group of the two people whose key opens the text.
    pub group_id: Uuid,
    pub kid: String,
    /// The encrypted text. Only the two people's devices can read it.
    pub sealed: String,
    pub created_at: Timestamp,
    pub read_at: Option<Timestamp>,
}

/// A message that the sender's device encrypted (ADR-008).
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SendMessageRequest {
    /// A new UUID from the device. Sending it again is refused with `MESSAGE_SENT`.
    pub id: Uuid,
    /// The sharing group of these two people.
    pub group_id: Uuid,
    /// The id of the group's current key.
    pub kid: String,
    /// base64url.
    pub sealed: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ConversationResponse {
    /// The other person.
    pub user_id: Uuid,
    /// `null` when their account is disabled.
    pub name: Option<String>,
    pub last: MessageResponse,
    pub unread: u32,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PostResponse {
    pub id: Uuid,
    /// `null` once the account is deleted.
    pub author_id: Option<Uuid>,
    /// `null` when the account is disabled or deleted.
    pub author_name: Option<String>,
    /// From the administrators to everybody.
    pub announcement: bool,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct CreatePostRequest {
    pub title: String,
    pub body: String,
    /// Administrators only. Left out, an administrator's post is an announcement.
    pub announcement: Option<bool>,
}
