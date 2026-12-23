//! Who runs the community besides living in it: committee members and maintenance staff.

mod entities;
mod repository;
mod service;

pub use crate::domains::team::entities::Duty;
pub use crate::domains::team::repository::TeamRepository;
pub use crate::domains::team::service::TeamService;
