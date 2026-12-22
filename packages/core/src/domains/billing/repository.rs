use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::billing::entities::{Bill, BillFilter, Month, Rate};
use crate::domains::household::Household;
use crate::domains::notification::Notification;
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait BillingRepository: Send + Sync {
    /// Every rate, newest month first.
    async fn rates(&self) -> DomainResult<Vec<Rate>>;

    /// The rate in force in `month`.
    async fn rate(&self, month: Month) -> DomainResult<Option<Rate>>;

    /// Sets or replaces the rate that starts in its month.
    async fn save_rate(&self, rate: &Rate) -> DomainResult<()>;

    /// Households in use without a standing bill for `month`, each with its members.
    async fn unbilled(&self, month: Month) -> DomainResult<Vec<(Household, Vec<Uuid>)>>;

    /// Saves the bills of households that still have none for the month, with the notifications
    /// about those, and returns the ids it saved.
    async fn issue(
        &self,
        bills: &[Bill],
        notifications: &[Notification],
    ) -> DomainResult<Vec<Uuid>>;

    /// Newest month first, then by household label.
    async fn list(
        &self,
        filter: &BillFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Bill>>;

    async fn get(&self, id: Uuid) -> DomainResult<Option<Bill>>;

    /// `false` when the bill is void already.
    async fn void(&self, id: Uuid, reason: &str, now: Timestamp) -> DomainResult<bool>;
}
