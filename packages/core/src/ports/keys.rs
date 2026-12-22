//! Port for the groups of accounts that share an encryption key. rsauth keeps them, and only the
//! members' devices have the key.

use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::errors::DomainResult;

#[async_trait]
pub trait KeyGroups: Send + Sync {
    /// The id of the group's current key, or `None` unless both of `people` hold it.
    async fn key(&self, group_id: Uuid, people: [Uuid; 2]) -> DomainResult<Option<String>>;
}
