//! Port for the groups of accounts that share an encryption key. rsauth keeps them, and only the
//! members' devices have the key.

use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::errors::DomainResult;

#[async_trait]
pub trait KeyGroups: Send + Sync {
    /// The id of the group's current key. `None` unless `sender` is in the group, and `recipient`
    /// is too or is invited to it.
    async fn key(
        &self,
        group_id: Uuid,
        sender: Uuid,
        recipient: Uuid,
    ) -> DomainResult<Option<String>>;
}
