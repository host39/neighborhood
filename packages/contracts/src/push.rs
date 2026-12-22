//! Devices that are told while the app is closed (Web Push).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PushSettingsResponse {
    /// The `applicationServerKey` to subscribe with, as base64url. `null` while push is not set
    /// up on this server. When it changes, a device has to subscribe again.
    pub public_key: Option<String>,
}

/// What the browser's `PushSubscription` or a UnifiedPush distributor returned. A push message
/// says `{"kind":"visitor_request"}` and nothing about the visitor.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SubscribePushRequest {
    /// An `https` address at the push service.
    pub endpoint: String,
    /// The key called `p256dh`, as base64url.
    pub public_key: String,
    /// The key called `auth`, as base64url.
    pub secret: String,
}

/// Without `endpoint`, none of the caller's devices is told any more.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct UnsubscribePushRequest {
    pub endpoint: Option<String>,
}
