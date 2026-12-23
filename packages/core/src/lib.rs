//! Domain layer: entities, services, repository ports, and shared errors.
//!
//! Add business domains under `src/domains/<name>/` and re-export them here.
//! See `docs/adr/001-domain-driven-design.md` for the layout and workflow.
//!
//! This crate must not depend on HTTP, database, or logging implementations.

pub mod adapters;
pub mod domains;
pub mod ports;
pub mod shared;

// Adapters (implementations of ports that need no other crate)
pub use crate::adapters::SystemClock;
// Domains
pub use crate::domains::amenity::{
    Amenity, AmenityChange, AmenityRepository, AmenityService, NewSlot, Reservation,
    ReservationDetails, ReservationFilter, ReserveOutcome, Slot, SlotDetails,
};
pub use crate::domains::assistant::{
    Answer as AssistantAnswer, AnswerTable, AssistantService, AssistantTools, LanguageModel,
    ModelMessage, ModelReply, ToolCall, ToolSpec,
};
pub use crate::domains::billing::{
    Bill, BillFilter, BillLine, BillStatus, BillingRepository, BillingService, BillingSummary,
    ChargeBasis, ExtraCharge, HomeStanding, IssuePreview, IssueSummary, Month, Payment,
    PaymentMethod, Rate, Standing, Terms,
};
pub use crate::domains::community::{
    CommunityRepository, CommunityService, ContactSettings, Conversation, Message, Neighbor,
    NeighborRecord, Post, PostView, SealedMessage, SettingsChange, Tie,
};
pub use crate::domains::gate::{
    Answer, Decision, ExpectedVisitor, Gate, GateChange, GateDeskRepository, GateDeskService,
    GateRepository, GateRules, GateService, GateSettings, GateSummary, ImageKind, NewPass,
    NewRequest, Pass, PassAssessment, PassKey, PassStanding, Photo, Refusal, RequestFilter,
    RequestStatus, RequestView, Visit, VisitFilter, VisitorKind, VisitorRequest, VisitorScope,
    WatchEntry, WeeklyWindow,
};
pub use crate::domains::household::{
    Home, Household, HouseholdChange, HouseholdDetails, HouseholdRepository, HouseholdService,
    Member, Membership, RegisteredHome, Relation, Residency,
};
pub use crate::domains::notification::{
    News, Notification, NotificationKind, NotificationRepository, NotificationService, notify,
};
pub use crate::domains::push::{
    Delivery, PushAlert, PushRepository, PushSender, PushService, PushSubscription,
};
pub use crate::domains::search::{HomeResult, SearchResults, SearchService};
pub use crate::domains::team::{Duty, TeamRepository, TeamService};
pub use crate::domains::ticket::{
    NewTicket, Ticket, TicketCategory, TicketChange, TicketDetails, TicketFilter, TicketPart,
    TicketRepository, TicketScope, TicketService, TicketStatus, TicketUpdate,
};
// Ports (interfaces implemented by adapters in other crates)
pub use crate::ports::accounts::{Account, Accounts};
pub use crate::ports::clock::Clock;
pub use crate::ports::keys::KeyGroups;
pub use crate::ports::logger::LogLevel;
// The caller, shared errors and types
pub use crate::shared::actor::{Actor, Role};
pub use crate::shared::constants::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
pub use crate::shared::errors::{BoxError, Context, DomainError, DomainResult};
pub use crate::shared::types::{Environment, PaginatedResult, PaginationOptions};
