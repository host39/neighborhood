use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::notification::entities::Notification;
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait NotificationRepository: Send + Sync {
    /// Newest first.
    async fn list(
        &self,
        user_id: Uuid,
        unread: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Notification>>;

    /// Marks the person's own notifications read: those in `ids`, or all of them.
    async fn read(&self, user_id: Uuid, ids: Option<&[Uuid]>, now: Timestamp) -> DomainResult<()>;

    async fn purge(&self, before: Timestamp) -> DomainResult<u64>;
}
