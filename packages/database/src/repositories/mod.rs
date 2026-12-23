//! `sqlx` implementations of the repository traits (ports) defined in `neighborhood-core`.
//!
//! Queries are checked at run time, so builds never need a database. Driver errors become
//! `DomainError::internal("database.<area>.<operation>.failed", error)`.

mod amenities;
mod billing;
mod community;
mod gate;
mod gate_desk;
mod households;
mod notifications;
mod push;
pub(crate) mod shared;
mod team;
mod tickets;

pub use crate::repositories::amenities::SqlxAmenityRepository;
pub use crate::repositories::billing::SqlxBillingRepository;
pub use crate::repositories::community::SqlxCommunityRepository;
pub use crate::repositories::gate::SqlxGateRepository;
pub use crate::repositories::gate_desk::SqlxGateDeskRepository;
pub use crate::repositories::households::SqlxHouseholdRepository;
pub use crate::repositories::notifications::SqlxNotificationRepository;
pub use crate::repositories::push::SqlxPushRepository;
pub use crate::repositories::team::SqlxTeamRepository;
pub use crate::repositories::tickets::SqlxTicketRepository;
