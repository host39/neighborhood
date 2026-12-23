//! Transport contracts: request and response DTOs shared by the API and the web app.
//!
//! - The API serializes these types and documents them in OpenAPI (`utoipa::ToSchema`).
//! - `cargo test -p neighborhood-contracts` exports TypeScript bindings to `ts/generated/`, which the
//!   Zod schemas in `ts/index.ts` must satisfy. Run `make contracts` after changing a type.
//!
//! JSON fields are camelCase on the wire. This crate must not depend on core, database, or
//! HTTP framework crates.

pub mod amenities;
pub mod assistant;
pub mod billing;
pub mod community;
pub mod envelopes;
pub mod error;
pub mod gate;
pub mod health;
pub mod households;
pub mod notifications;
pub mod push;
pub mod search;
pub mod team;
pub mod tickets;

pub use crate::amenities::{
    AmenityResponse, CreateAmenityRequest, PublishSlotsRequest, ReservationResponse,
    ReserveSlotRequest, SlotInput, SlotResponse, UpdateAmenityRequest,
};
pub use crate::assistant::{
    AnswerTableResponse, AskAssistantRequest, AssistantAnswerResponse, AssistantMessage, Speaker,
};
pub use crate::billing::{
    BillLineResponse, BillResponse, BillStanding, BillStatus, BillingSummaryResponse, BillingTerms,
    BillsPreviewResponse, ChargeBasis, ExtraChargeRequest, ExtraChargeResponse, IssueBillsRequest,
    IssueBillsResponse, PaymentMethod, PaymentResponse, RateResponse, RecordPaymentRequest,
    SetRateRequest, VoidBillRequest,
};
pub use crate::community::{
    ContactSettingsResponse, ConversationResponse, CreatePostRequest, MessageResponse,
    NeighborResponse, PostResponse, SendMessageRequest, UpdateContactSettingsRequest,
};
pub use crate::envelopes::{DetailsResponse, ListResponse};
pub use crate::error::ErrorResponse;
pub use crate::gate::{
    AdmitPassRequest, CreateGateRequest, CreatePassRequest, CreateVisitorRequest,
    DecideVisitorRequest, ExpectedVisitorResponse, GatePassResponse, GateResponse, GateRules,
    GateSummaryResponse, PassCheckResponse, PassCodeRequest, PassRefusal, PassResponse,
    UpdateGateRequest, VisitResponse, VisitorAnswer, VisitorKind, VisitorRequestResponse,
    VisitorRequestStatus, WatchEntryResponse, WatchRequest, Weekday, WeeklyHours,
};
pub use crate::health::{HealthResponse, ReadyResponse, RootResponse};
pub use crate::households::{
    CreateHouseholdRequest, HomeResponse, HouseholdChoiceResponse, HouseholdDetailsResponse,
    HouseholdResponse, MeResponse, MemberResponse, Relation, Role, SaveMemberRequest,
    UpdateHouseholdRequest,
};
pub use crate::notifications::{
    LiveEvent, NotificationKind, NotificationResponse, ReadNotificationsRequest,
};
pub use crate::push::{PushSettingsResponse, SubscribePushRequest, UnsubscribePushRequest};
pub use crate::search::{HomeResultResponse, SearchResponse};
pub use crate::team::{AssignDutyRequest, Duty, TeamMemberResponse};
pub use crate::tickets::{
    OpenTicketRequest, TicketCategory, TicketDetailsResponse, TicketResponse, TicketStatus,
    TicketUpdateResponse, UpdateTicketRequest,
};
