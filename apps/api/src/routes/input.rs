//! What several routes take or answer.

use neighborhood_contracts::ErrorResponse;
use neighborhood_core::{DomainResult, PaginationOptions};
use serde::Deserialize;
use utoipa::{IntoParams, IntoResponses};

/// `?limit=&offset=`.
#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Page {
    /// 1 to 100, 25 when left out.
    limit: Option<u32>,
    offset: Option<u32>,
}

impl Page {
    pub fn options(self) -> DomainResult<PaginationOptions> {
        PaginationOptions::new(self.limit, self.offset)
    }
}

/// `?archived=`.
#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Archived {
    /// Also list archived ones. Only administrators see them.
    #[serde(default)]
    pub archived: bool,
}

/// The failures every signed-in route can answer with, for the OpenAPI document.
#[derive(IntoResponses)]
pub enum Failures {
    /// A value is not valid
    #[response(status = BAD_REQUEST)]
    Invalid(ErrorResponse),
    /// No valid bearer token
    #[response(status = UNAUTHORIZED)]
    SignedOut(ErrorResponse),
    /// The caller may not do this
    #[response(status = FORBIDDEN)]
    Forbidden(ErrorResponse),
    /// It does not exist, or the caller may not know that it does
    #[response(status = NOT_FOUND)]
    Missing(ErrorResponse),
    /// A rule refuses it; `code` says which
    #[response(status = UNPROCESSABLE_ENTITY)]
    Refused(ErrorResponse),
}
