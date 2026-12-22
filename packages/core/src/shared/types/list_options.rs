use crate::shared::constants::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};
use crate::shared::errors::{DomainError, DomainResult};

/// A slice of items plus the total count. Use in services that return pages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PaginationOptions {
    pub limit: u32,
    pub offset: u32,
}

impl PaginationOptions {
    /// The page a request asks for, with defaults for what it leaves out.
    pub fn new(limit: Option<u32>, offset: Option<u32>) -> DomainResult<Self> {
        let limit = limit.unwrap_or(DEFAULT_PAGE_SIZE);
        if !(1..=MAX_PAGE_SIZE).contains(&limit) {
            return Err(
                DomainError::validation(format!("Ask for 1 to {MAX_PAGE_SIZE} items."))
                    .with_field("limit"),
            );
        }
        Ok(Self {
            limit,
            offset: offset.unwrap_or(0),
        })
    }
}

impl Default for PaginationOptions {
    fn default() -> Self {
        Self {
            limit: DEFAULT_PAGE_SIZE,
            offset: 0,
        }
    }
}
