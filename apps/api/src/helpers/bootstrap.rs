//! The composition root: prepares the schema, starts rsauth, and wires every service.

use std::sync::Arc;

use axum::Router;
use neighborhood_core::{
    AmenityService, BillingService, BoxError, Clock, CommunityService, GateService, GateSettings,
    HouseholdRepository, HouseholdService, NotificationService, Residency, SystemClock,
    TicketService,
};
use neighborhood_database::operations::migrate;
use neighborhood_database::repositories::{
    SqlxAmenityRepository, SqlxBillingRepository, SqlxCommunityRepository, SqlxGateRepository,
    SqlxHouseholdRepository, SqlxNotificationRepository, SqlxTicketRepository,
};
use neighborhood_database::{DbPool, Env};
use neighborhood_logger::LoggerOptions;
use tokio::task::JoinHandle;

use crate::config::{AppConfig, AppState};
use crate::helpers::auth::{Directory, Identity};
use crate::helpers::purge;
use crate::{AppDependencies, create_app};

pub struct ApiContext {
    pub config: AppConfig,
    pub app: Router,
    pub db: DbPool,
    /// The hourly cleanup. Abort it before closing the pool.
    pub purge: JoinHandle<()>,
}

impl ApiContext {
    /// Builds the context from the process environment. Must run inside a Tokio runtime.
    pub async fn create() -> Result<Self, BoxError> {
        let config = AppConfig::parse(&Env::load())?;
        neighborhood_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;

        let db = neighborhood_database::create_pool(&config.db);
        migrate::prepare(&db, config.auto_migrate).await?;
        let identity = Identity::start(db.clone(), &config.identity).await?;
        let state = wire(
            db.clone(),
            identity.directory(),
            Arc::new(SystemClock),
            config.gate.clone(),
        );
        let purge = purge::start(state.clone(), identity.clone());
        let app = create_app(AppDependencies {
            config: config.clone(),
            state,
            identity,
        });

        Ok(Self {
            config,
            app,
            db,
            purge,
        })
    }
}

/// Builds every service on its repository.
pub fn wire(
    db: DbPool,
    accounts: Directory,
    clock: Arc<dyn Clock>,
    gate: GateSettings,
) -> AppState {
    let accounts = Arc::new(accounts);
    let households: Arc<dyn HouseholdRepository> =
        Arc::new(SqlxHouseholdRepository::new(db.clone()));
    let residency = Residency::new(Arc::clone(&households));
    AppState {
        households: Arc::new(HouseholdService::new(
            Arc::clone(&households),
            accounts.clone(),
            Arc::clone(&clock),
        )),
        billing: Arc::new(BillingService::new(
            Arc::new(SqlxBillingRepository::new(db.clone())),
            residency.clone(),
            Arc::clone(&clock),
        )),
        amenities: Arc::new(AmenityService::new(
            Arc::new(SqlxAmenityRepository::new(db.clone())),
            residency.clone(),
            Arc::clone(&clock),
        )),
        tickets: Arc::new(TicketService::new(
            Arc::new(SqlxTicketRepository::new(db.clone())),
            residency.clone(),
            Arc::clone(&clock),
        )),
        gate: Arc::new(GateService::new(
            Arc::new(SqlxGateRepository::new(db.clone())),
            households,
            accounts.clone(),
            Arc::clone(&clock),
            gate,
        )),
        community: Arc::new(CommunityService::new(
            Arc::new(SqlxCommunityRepository::new(db.clone())),
            residency,
            accounts,
            Arc::clone(&clock),
        )),
        notifications: Arc::new(NotificationService::new(
            Arc::new(SqlxNotificationRepository::new(db.clone())),
            clock,
        )),
        db,
    }
}
