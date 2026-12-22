use std::sync::Arc;

use neighborhood_core::{
    AmenityService, BillingService, CommunityService, GateService, HouseholdService,
    NotificationService, PushService, TicketService,
};
use neighborhood_database::DbPool;

use crate::helpers::auth::Sessions;
use crate::helpers::news::Newsroom;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
    pub sessions: Sessions,
    pub newsroom: Newsroom,
    pub households: Arc<HouseholdService>,
    pub billing: Arc<BillingService>,
    pub amenities: Arc<AmenityService>,
    pub tickets: Arc<TicketService>,
    pub gate: Arc<GateService>,
    pub community: Arc<CommunityService>,
    pub notifications: Arc<NotificationService>,
    pub push: Arc<PushService>,
}
