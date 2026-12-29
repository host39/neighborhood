//! One search over what the caller may see. It asks the other services as the caller, so it can
//! never find more than their lists show. Messages are private to two people
//! and stay out.

mod service;

pub use crate::domains::search::service::{HomeResult, SearchResults, SearchService};
