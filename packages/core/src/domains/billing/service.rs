use std::collections::HashSet;
use std::sync::Arc;

use uuid::Uuid;

use crate::domains::billing::entities::{Bill, BillFilter, IssueSummary, Month, Rate};
use crate::domains::billing::repository::BillingRepository;
use crate::domains::household::Residency;
use crate::domains::notification::{NotificationKind, notify};
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::text;
use crate::shared::types::{PaginatedResult, PaginationOptions};

const REASON_MAX: usize = 500;

pub struct BillingService {
    billing: Arc<dyn BillingRepository>,
    residency: Residency,
    clock: Arc<dyn Clock>,
}

impl BillingService {
    pub fn new(
        billing: Arc<dyn BillingRepository>,
        residency: Residency,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            billing,
            residency,
            clock,
        }
    }

    /// Residents see the rates too, so they can check their bills.
    pub async fn rates(&self, actor: &Actor) -> DomainResult<Vec<Rate>> {
        self.residency.require_community(actor).await?;
        self.billing.rates().await
    }

    pub async fn set_rate(
        &self,
        actor: &Actor,
        month: Month,
        price: u32,
        currency: &str,
    ) -> DomainResult<Rate> {
        actor.require_administrator()?;
        let rate = Rate::new(month, price, currency)?;
        self.billing.save_rate(&rate).await?;
        Ok(rate)
    }

    /// Bills every household in use that has no standing bill for `month`. Running it again only
    /// bills the households that were added, or whose bill was voided, since.
    pub async fn issue(&self, actor: &Actor, month: Month) -> DomainResult<IssueSummary> {
        actor.require_administrator()?;
        let rate = self.billing.rate(month).await?.ok_or_else(|| {
            DomainError::business_rule(
                format!("Set a maintenance rate for {month} or an earlier month first."),
                "RATE_MISSING",
            )
        })?;
        let now = self.clock.now();
        let mut bills = Vec::new();
        let mut notifications = Vec::new();
        for (household, members) in self.billing.unbilled(month).await? {
            let bill = Bill::issue(&household, month, &rate, now);
            notifications.extend(notify(members, NotificationKind::Bill, bill.id, now));
            bills.push(bill);
        }
        let saved: HashSet<Uuid> = self
            .billing
            .issue(&bills, &notifications)
            .await?
            .into_iter()
            .collect();
        bills.retain(|bill| saved.contains(&bill.id));
        Ok(IssueSummary {
            issued: u32::try_from(bills.len()).unwrap_or(u32::MAX),
            amount: bills.iter().map(|bill| bill.amount).sum(),
        })
    }

    /// Administrators see every bill, residents those of their households.
    pub async fn list(
        &self,
        actor: &Actor,
        household_id: Option<Uuid>,
        month: Option<Month>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Bill>> {
        let households = if actor.is_administrator() {
            household_id.map(|id| vec![id])
        } else if let Some(id) = household_id {
            self.residency.require_home(actor, id).await?;
            Some(vec![id])
        } else {
            self.residency.require_resident(actor).await?;
            let homes = self.residency.homes(actor).await?;
            Some(homes.iter().map(|home| home.household.id).collect())
        };
        self.billing
            .list(&BillFilter { households, month }, page)
            .await
    }

    pub async fn get(&self, actor: &Actor, id: Uuid) -> DomainResult<Bill> {
        let missing = || DomainError::not_found("Bill", id.to_string());
        let bill = self.billing.get(id).await?.ok_or_else(missing)?;
        if !actor.is_administrator() {
            self.residency
                .require_home(actor, bill.household_id)
                .await
                .map_err(|error| match error {
                    DomainError::EntityNotFound { .. } => missing(),
                    other => other,
                })?;
        }
        Ok(bill)
    }

    /// Withdraws a wrong bill. It stays visible with the reason, and the next run of issuing makes
    /// a new one.
    pub async fn void(&self, actor: &Actor, id: Uuid, reason: &str) -> DomainResult<Bill> {
        actor.require_administrator()?;
        let reason = text::line("reason", reason, REASON_MAX)?;
        self.get(actor, id).await?;
        if !self.billing.void(id, &reason, self.clock.now()).await? {
            return Err(DomainError::business_rule(
                "This bill is void already.",
                "BILL_VOID",
            ));
        }
        self.get(actor, id).await
    }
}
