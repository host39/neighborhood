use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

use crate::domains::billing::entities::{
    Bill, BillFilter, BillingSummary, ExtraCharge, HomeStanding, Month, Payment, Rate, Terms,
};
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

    async fn terms(&self) -> DomainResult<Terms>;

    async fn save_terms(&self, terms: &Terms) -> DomainResult<()>;

    /// In the order they were added.
    async fn charges(&self) -> DomainResult<Vec<ExtraCharge>>;

    async fn insert_charge(&self, charge: &ExtraCharge) -> DomainResult<()>;

    /// `false` when it does not exist.
    async fn update_charge(&self, charge: &ExtraCharge) -> DomainResult<bool>;

    async fn delete_charge(&self, id: Uuid) -> DomainResult<()>;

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

    /// `overdue_on` is today. Only bills in `currency` are counted.
    async fn summary(
        &self,
        month: Month,
        currency: &str,
        overdue_on: Date,
    ) -> DomainResult<BillingSummary>;

    /// Every home that ever had a bill in `currency`, by label. `late` counts bills from `since` on.
    async fn homes(
        &self,
        since: Option<Month>,
        currency: &str,
        today: Date,
    ) -> DomainResult<Vec<HomeStanding>>;

    /// `false` when the bill is paid or void already.
    async fn pay(&self, id: Uuid, payment: &Payment) -> DomainResult<bool>;

    /// Takes a payment back that was noted down by mistake. `false` when there is none.
    async fn unpay(&self, id: Uuid) -> DomainResult<bool>;

    /// Reminds the members of an unpaid bill's household, unless they were since `since`.
    /// `false` when nobody was told.
    async fn remind(&self, id: Uuid, since: Timestamp, now: Timestamp) -> DomainResult<bool>;

    /// Reminds the households of unpaid bills that are due within the days of the terms and that
    /// were issued before `issued_before`, each bill once. Returns how many bills that were.
    async fn remind_due(
        &self,
        today: Date,
        issued_before: Timestamp,
        now: Timestamp,
    ) -> DomainResult<u64>;

    /// `false` when the bill is paid or void already.
    async fn void(&self, id: Uuid, reason: &str, now: Timestamp) -> DomainResult<bool>;
}
