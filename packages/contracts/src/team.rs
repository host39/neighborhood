//! Who runs the community besides living in it.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::households::Role;

/// A job on top of an ordinary account. Administrators and gate staff have roles of their own.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Duty {
    /// Posts, the help desk and amenities, and may read bills.
    Committee,
    /// Works on the tickets that are assigned to them.
    Maintenance,
}

/// Somebody a ticket can be assigned to.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TeamMemberResponse {
    pub user_id: Uuid,
    pub name: String,
    pub role: Role,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct AssignDutyRequest {
    pub duty: Duty,
}
