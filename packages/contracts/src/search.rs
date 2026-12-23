//! One search over what the caller may see.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::amenities::AmenityResponse;
use crate::community::{NeighborResponse, PostResponse};
use crate::gate::VisitorRequestResponse;
use crate::tickets::TicketResponse;

/// At most five of each kind. A kind the caller has nothing to do with is empty.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    /// For administrators.
    pub homes: Vec<HomeResultResponse>,
    pub neighbors: Vec<NeighborResponse>,
    pub tickets: Vec<TicketResponse>,
    pub visitors: Vec<VisitorRequestResponse>,
    pub posts: Vec<PostResponse>,
    pub amenities: Vec<AmenityResponse>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct HomeResultResponse {
    pub id: Uuid,
    pub label: String,
    /// Square feet.
    pub area: u32,
    /// Names of the people who belong to it.
    pub residents: Vec<String>,
    /// How many of its bills are overdue.
    pub overdue: u32,
}
