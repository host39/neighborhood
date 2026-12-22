//! Port for reading accounts. Sign-in, sessions and roles belong to rsauth; the domain only needs
//! to know who somebody is.

use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::actor::Role;
use crate::shared::errors::DomainResult;

/// An account that can sign in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub role: Role,
}

#[async_trait]
pub trait Accounts: Send + Sync {
    /// The active accounts among `ids`, in any order. Disabled, pending and deleted ones are left
    /// out.
    async fn active(&self, ids: &[Uuid]) -> DomainResult<Vec<Account>>;
}
