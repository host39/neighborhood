//! Who may come in: passes residents make in advance, requests gate staff send for visitors
//! without one, the log of admitted visits, and what the committee sets for all of it.

mod desk;
mod desk_service;
mod entities;
mod pass;
mod repository;
mod service;

pub use crate::domains::gate::desk::{Gate, GateChange, GateRules, GateSummary, WatchEntry};
pub use crate::domains::gate::desk_service::GateDeskService;
pub(crate) use crate::domains::gate::entities::ANSWER_MINUTES;
pub use crate::domains::gate::entities::{
    Answer, Decision, ImageKind, NewRequest, Photo, RequestFilter, RequestStatus, RequestView,
    Visit, VisitFilter, VisitorKind, VisitorRequest, VisitorScope,
};
pub use crate::domains::gate::pass::{
    ExpectedVisitor, NewPass, Pass, PassAssessment, PassKey, PassStanding, Refusal, WeeklyWindow,
    pass_code,
};
pub use crate::domains::gate::repository::{GateDeskRepository, GateRepository};
pub use crate::domains::gate::service::{GateService, GateSettings};
