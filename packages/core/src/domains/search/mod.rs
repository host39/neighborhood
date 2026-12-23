//! One search over what the caller may see. It asks the other services as the caller, so it can
//! never find more than their lists show. Messages are encrypted from device to device, so nobody
//! but the two people can search them.

mod service;

pub use crate::domains::search::service::{HomeResult, SearchResults, SearchService};
