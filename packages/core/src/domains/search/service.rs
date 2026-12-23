use std::collections::HashMap;
use std::sync::Arc;

use futures_util::future::{try_join, try_join5};
use uuid::Uuid;

use crate::domains::amenity::{Amenity, AmenityService};
use crate::domains::billing::BillingService;
use crate::domains::community::{CommunityService, Neighbor, PostView};
use crate::domains::gate::{GateService, RequestView};
use crate::domains::household::{HouseholdService, RegisteredHome};
use crate::domains::ticket::{Ticket, TicketService};
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::text;
use crate::shared::types::{PaginatedResult, PaginationOptions};

const QUERY_MAX: usize = 100;
/// Of each kind. Whoever needs more types more.
const RESULTS: PaginationOptions = PaginationOptions {
    limit: 5,
    offset: 0,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HomeResult {
    pub home: RegisteredHome,
    /// How many of its bills are overdue.
    pub overdue: u32,
}

/// What was found, the best page of each kind. A kind the caller has nothing to do with is empty.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SearchResults {
    pub homes: Vec<HomeResult>,
    pub neighbors: Vec<Neighbor>,
    pub tickets: Vec<Ticket>,
    /// Names of the people in the tickets.
    pub ticket_names: HashMap<Uuid, String>,
    pub visitors: Vec<RequestView>,
    pub posts: Vec<PostView>,
    pub amenities: Vec<Amenity>,
}

pub struct SearchService {
    pub households: Arc<HouseholdService>,
    pub billing: Arc<BillingService>,
    pub community: Arc<CommunityService>,
    pub tickets: Arc<TicketService>,
    pub gate: Arc<GateService>,
    pub amenities: Arc<AmenityService>,
}

impl SearchService {
    /// A single character would match nearly everything, so it finds nothing.
    pub async fn search(&self, actor: &Actor, query: &str) -> DomainResult<SearchResults> {
        let query = text::line("q", query, QUERY_MAX)?.to_lowercase();
        if query.chars().count() < 2 {
            return Ok(SearchResults::default());
        }
        let query = query.as_str();
        let community = async {
            try_join5(
                async { visible(self.community.neighbors(actor, Some(query), RESULTS).await) },
                async {
                    let tickets = self
                        .tickets
                        .list(actor, None, None, false, Some(query), RESULTS)
                        .await;
                    match tickets {
                        Ok((found, names)) => Ok((found.items, names)),
                        Err(DomainError::Forbidden { .. }) => Ok(Default::default()),
                        Err(error) => Err(error),
                    }
                },
                async { visible(self.gate.requests(actor, false, Some(query), RESULTS).await) },
                async { visible(self.community.posts(actor, Some(query), RESULTS).await) },
                async {
                    visible(
                        self.amenities
                            .list(actor, false, Some(query), RESULTS)
                            .await,
                    )
                },
            )
            .await
        };
        let (homes, (neighbors, (tickets, ticket_names), visitors, posts, amenities)) =
            try_join(self.homes(actor, query), community).await?;
        Ok(SearchResults {
            homes,
            neighbors,
            tickets,
            ticket_names,
            visitors,
            posts,
            amenities,
        })
    }

    async fn homes(&self, actor: &Actor, query: &str) -> DomainResult<Vec<HomeResult>> {
        let homes = visible(self.households.registry(actor, Some(query), RESULTS).await)?;
        if homes.is_empty() {
            return Ok(Vec::new());
        }
        let standings = self.billing.homes(actor, None).await?;
        let overdue: HashMap<_, _> = standings
            .into_iter()
            .map(|standing| (standing.household_id, standing.overdue))
            .collect();
        Ok(homes
            .into_iter()
            .map(|home| HomeResult {
                overdue: overdue.get(&home.household.id).copied().unwrap_or(0),
                home,
            })
            .collect())
    }
}

/// What the caller may not list is not found, which is not a failure of the search.
fn visible<T>(found: DomainResult<PaginatedResult<T>>) -> DomainResult<Vec<T>> {
    match found {
        Ok(found) => Ok(found.items),
        Err(DomainError::Forbidden { .. }) => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}
