//! Monthly maintenance bills: a household's floor area times the rate of the month.

mod entities;
mod repository;
mod service;

pub use crate::domains::billing::entities::{Bill, BillFilter, IssueSummary, Month, Rate};
pub use crate::domains::billing::repository::BillingRepository;
pub use crate::domains::billing::service::BillingService;
