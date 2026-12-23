//! Homes, their floor area and the people who live in them.

mod entities;
mod repository;
mod residency;
mod service;

pub use crate::domains::household::entities::{
    Home, Household, HouseholdChange, HouseholdDetails, Member, Membership, RegisteredHome,
    Relation,
};
pub use crate::domains::household::repository::HouseholdRepository;
pub use crate::domains::household::residency::Residency;
pub use crate::domains::household::service::HouseholdService;
