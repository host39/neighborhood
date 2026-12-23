//! The composition root: prepares the schema, starts rsauth and the background work, and wires
//! every service.

use std::sync::Arc;

use axum::Router;
use neighborhood_assistant::ChatModel;
use neighborhood_core::{
    AmenityService, AssistantService, AssistantTools, BillingService, BoxError, Clock,
    CommunityService, GateDeskService, GateService, GateSettings, HouseholdRepository,
    HouseholdService, LanguageModel, NotificationService, PushSender, PushService, Residency,
    SearchService, SystemClock, TeamRepository, TeamService, TicketService,
};
use neighborhood_database::operations::migrate;
use neighborhood_database::repositories::{
    SqlxAmenityRepository, SqlxBillingRepository, SqlxCommunityRepository, SqlxGateDeskRepository,
    SqlxGateRepository, SqlxHouseholdRepository, SqlxNotificationRepository, SqlxPushRepository,
    SqlxTeamRepository, SqlxTicketRepository,
};
use neighborhood_database::{DbPool, Env, NewsFeed};
use neighborhood_logger::LoggerOptions;
use neighborhood_push::WebPush;
use tokio::task::JoinSet;

use crate::config::{AppConfig, AppState};
use crate::helpers::auth::{Duties, Identity};
use crate::helpers::news::{self, Newsroom};
use crate::helpers::{purge, push};
use crate::{AppDependencies, create_app};

pub struct ApiContext {
    pub config: AppConfig,
    pub app: Router,
    pub db: DbPool,
    /// The hourly cleanup, the news and the push alerts. Stop them before closing the pool.
    pub background: JoinSet<()>,
    pub newsroom: Newsroom,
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
        let sender = match config.push.clone() {
            Some(config) => Some(Arc::new(WebPush::new(config)?) as Arc<dyn PushSender>),
            None => None,
        };
        let model = match config.model.clone() {
            Some(config) => Some(Arc::new(ChatModel::new(config)?) as Arc<dyn LanguageModel>),
            None => None,
        };
        let state = wire(
            db.clone(),
            &identity,
            Arc::new(SystemClock),
            config.gate.clone(),
            sender,
            model,
        );
        let newsroom = state.newsroom.clone();
        let mut background = JoinSet::new();
        background.spawn(purge::run(state.clone(), identity.clone()));
        let feed = NewsFeed::start(&db).await?;
        background.spawn(news::run(db.clone(), feed, newsroom.clone()));
        if state.push.public_key().is_some() {
            background.spawn(push::run(Arc::clone(&state.push), newsroom.clone()));
        }
        let app = create_app(AppDependencies {
            config: config.clone(),
            state,
            identity,
        });

        Ok(Self {
            config,
            app,
            db,
            background,
            newsroom,
        })
    }
}

/// Builds every service on its repository. Without a `sender`, push is off, and without a `model`,
/// the assistant is.
pub fn wire(
    db: DbPool,
    identity: &Identity,
    clock: Arc<dyn Clock>,
    gate: GateSettings,
    sender: Option<Arc<dyn PushSender>>,
    model: Option<Arc<dyn LanguageModel>>,
) -> AppState {
    let team: Arc<dyn TeamRepository> = Arc::new(SqlxTeamRepository::new(db.clone()));
    let duties = Duties::new(Arc::clone(&team));
    let accounts = Arc::new(identity.directory(duties.clone()));
    let households: Arc<dyn HouseholdRepository> =
        Arc::new(SqlxHouseholdRepository::new(db.clone()));
    let residency = Residency::new(Arc::clone(&households));
    let gate_desk = Arc::new(SqlxGateDeskRepository::new(db.clone()));
    let zone = gate.zone.clone();
    let household_service = Arc::new(HouseholdService::new(
        Arc::clone(&households),
        accounts.clone(),
        Arc::clone(&clock),
    ));
    let billing = Arc::new(BillingService::new(
        Arc::new(SqlxBillingRepository::new(db.clone())),
        residency.clone(),
        Arc::clone(&clock),
        gate.zone.clone(),
    ));
    let amenities = Arc::new(AmenityService::new(
        Arc::new(SqlxAmenityRepository::new(db.clone())),
        residency.clone(),
        Arc::clone(&clock),
    ));
    let tickets = Arc::new(TicketService::new(
        Arc::new(SqlxTicketRepository::new(db.clone())),
        residency.clone(),
        accounts.clone(),
        Arc::clone(&clock),
    ));
    let gate_service = Arc::new(GateService::new(
        Arc::new(SqlxGateRepository::new(db.clone())),
        gate_desk.clone(),
        households,
        accounts.clone(),
        Arc::clone(&clock),
        gate,
    ));
    let community = Arc::new(CommunityService::new(
        Arc::new(SqlxCommunityRepository::new(db.clone())),
        residency.clone(),
        accounts.clone(),
        Arc::new(identity.key_groups()),
        Arc::clone(&clock),
    ));
    let search = SearchService {
        households: Arc::clone(&household_service),
        billing: Arc::clone(&billing),
        community: Arc::clone(&community),
        tickets: Arc::clone(&tickets),
        gate: Arc::clone(&gate_service),
        amenities: Arc::clone(&amenities),
    };
    let tools = AssistantTools {
        households: Arc::clone(&household_service),
        billing: Arc::clone(&billing),
        tickets: Arc::clone(&tickets),
        gate: Arc::clone(&gate_service),
        amenities: Arc::clone(&amenities),
        community: Arc::clone(&community),
        zone,
    };
    AppState {
        households: household_service,
        team: Arc::new(TeamService::new(team, accounts.clone(), Arc::clone(&clock))),
        billing,
        amenities,
        tickets,
        gate: gate_service,
        gate_desk: Arc::new(GateDeskService::new(
            gate_desk,
            residency,
            Arc::clone(&clock),
        )),
        community,
        notifications: Arc::new(NotificationService::new(
            Arc::new(SqlxNotificationRepository::new(db.clone())),
            Arc::clone(&clock),
        )),
        push: Arc::new(PushService::new(
            Arc::new(SqlxPushRepository::new(db.clone())),
            accounts,
            clock,
            sender,
        )),
        sessions: identity.sessions(duties.clone()),
        duties,
        search: Arc::new(search),
        assistant: Arc::new(AssistantService::new(model, tools)),
        newsroom: Newsroom::default(),
        db,
    }
}
