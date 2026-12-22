use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::notification::Notification;
use crate::domains::ticket::entities::{Ticket, TicketFilter, TicketStatus, TicketUpdate};
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait TicketRepository: Send + Sync {
    /// Last changed first.
    async fn list(
        &self,
        filter: &TicketFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Ticket>>;

    async fn get(&self, id: Uuid) -> DomainResult<Option<Ticket>>;

    /// Oldest first.
    async fn updates(&self, ticket_id: Uuid) -> DomainResult<Vec<TicketUpdate>>;

    async fn insert(&self, ticket: &Ticket) -> DomainResult<()>;

    /// Saves the update, moves the ticket and saves the notifications. `false`, and nothing
    /// saved, when the ticket is no longer `expected`.
    async fn update(
        &self,
        update: &TicketUpdate,
        expected: TicketStatus,
        notifications: &[Notification],
    ) -> DomainResult<bool>;
}
