//! The signed-in caller, households and who lives in them.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// What the account may do.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Runs the community.
    Administrator,
    /// Works at the gate.
    Gate,
    /// A resident who helps to run the community.
    Committee,
    /// Works on the tickets that are assigned to them.
    Maintenance,
    Resident,
}

/// What somebody is to a home.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Owner,
    Tenant,
    /// Lives with the owner or the tenant.
    Family,
}

/// `GET /api/me`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MeResponse {
    pub user_id: Uuid,
    pub role: Role,
    /// The households the caller lives in. Without one, a resident sees nothing of the community.
    pub households: Vec<HomeResponse>,
    /// The caller may ask the assistant.
    pub assistant: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct HomeResponse {
    pub id: Uuid,
    pub label: String,
    /// Square feet.
    pub area: u32,
    pub relation: Relation,
    /// The caller owns the home and lives elsewhere.
    pub absent: bool,
    /// When the caller joined.
    pub since: Timestamp,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct HouseholdResponse {
    pub id: Uuid,
    pub label: String,
    /// Square feet.
    pub area: u32,
    pub created_at: Timestamp,
    pub archived_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct HouseholdDetailsResponse {
    pub household: HouseholdResponse,
    pub members: Vec<MemberResponse>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MemberResponse {
    pub user_id: Uuid,
    /// `null` when the account is disabled.
    pub name: Option<String>,
    pub relation: Relation,
    /// An owner who lives elsewhere.
    pub absent: bool,
    pub since: Timestamp,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SaveMemberRequest {
    pub relation: Relation,
    /// Lives elsewhere, which only an owner can. `false` when left out.
    pub absent: Option<bool>,
}

/// A household as gate staff see it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct HouseholdChoiceResponse {
    pub id: Uuid,
    pub label: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct CreateHouseholdRequest {
    pub label: String,
    /// Whole square feet.
    pub area: u32,
}

/// Fields left out stay as they are.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct UpdateHouseholdRequest {
    pub label: Option<String>,
    pub area: Option<u32>,
    pub archived: Option<bool>,
}
