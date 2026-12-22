use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::push::entities::PushSubscription;
use crate::shared::errors::DomainResult;

#[async_trait]
pub trait PushRepository: Send + Sync {
    /// Saves the device, which stops belonging to anybody else, and keeps only the person's
    /// `limit` newest ones.
    async fn register(&self, subscription: &PushSubscription, limit: u32) -> DomainResult<()>;

    /// Forgets the person's device with this endpoint, or all of their devices.
    async fn forget(&self, user_id: Uuid, endpoint: Option<&str>) -> DomainResult<()>;

    /// Drops a device the push service no longer knows.
    async fn remove(&self, id: Uuid) -> DomainResult<()>;

    async fn subscriptions(&self, users: &[Uuid]) -> DomainResult<Vec<PushSubscription>>;

    /// Who still has to be told about a visitor who has been waiting since `since` or later, and
    /// when each was announced. Each is handed out once, even when two servers ask together.
    async fn claim(&self, since: Timestamp, now: Timestamp)
    -> DomainResult<Vec<(Uuid, Timestamp)>>;

    /// Deletes devices that were last registered before `before`.
    async fn purge(&self, before: Timestamp) -> DomainResult<u64>;
}
