use std::collections::HashSet;
use std::sync::Arc;

use jiff::ToSpan;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use uuid::Uuid;

use crate::domains::billing::entities::{
    Bill, BillFilter, BillingSummary, CHARGES_MAX, ChargeBasis, ExtraCharge, HomeStanding,
    IssuePreview, IssueRun, IssueSummary, Month, PaymentMethod, Rate, Standing, Terms,
};
use crate::domains::billing::repository::BillingRepository;
use crate::domains::household::Residency;
use crate::domains::notification::{NotificationKind, notify};
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::text;
use crate::shared::types::{PaginatedResult, PaginationOptions};

const REASON_MAX: usize = 500;
/// Between two reminders of one bill, and between issuing one and its first reminder.
const REMINDER_PAUSE_HOURS: i64 = 24;

pub struct BillingService {
    billing: Arc<dyn BillingRepository>,
    residency: Residency,
    clock: Arc<dyn Clock>,
    /// The community's, for due dates.
    zone: TimeZone,
}

impl BillingService {
    pub fn new(
        billing: Arc<dyn BillingRepository>,
        residency: Residency,
        clock: Arc<dyn Clock>,
        zone: TimeZone,
    ) -> Self {
        Self {
            billing,
            residency,
            clock,
            zone,
        }
    }

    pub fn today(&self) -> Date {
        self.zone.to_datetime(self.clock.now()).date()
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

    pub async fn terms(&self, actor: &Actor) -> DomainResult<Terms> {
        actor.require_committee()?;
        self.billing.terms().await
    }

    /// Bills issued before keep their due date and late fee.
    pub async fn set_terms(&self, actor: &Actor, terms: Terms) -> DomainResult<Terms> {
        actor.require_administrator()?;
        self.billing.save_terms(&terms).await?;
        Ok(terms)
    }

    pub async fn charges(&self, actor: &Actor) -> DomainResult<Vec<ExtraCharge>> {
        actor.require_committee()?;
        self.billing.charges().await
    }

    pub async fn add_charge(
        &self,
        actor: &Actor,
        name: &str,
        basis: ChargeBasis,
        price: u32,
    ) -> DomainResult<ExtraCharge> {
        actor.require_administrator()?;
        let charge = ExtraCharge::new(Uuid::now_v7(), name, basis, price)?;
        if self.billing.charges().await?.len() >= CHARGES_MAX {
            return Err(DomainError::business_rule(
                format!("There can be {CHARGES_MAX} extra charges. Remove one first."),
                "TOO_MANY_CHARGES",
            ));
        }
        self.billing.insert_charge(&charge).await?;
        Ok(charge)
    }

    /// Bills issued before keep the charge as it was.
    pub async fn update_charge(
        &self,
        actor: &Actor,
        id: Uuid,
        name: &str,
        basis: ChargeBasis,
        price: u32,
    ) -> DomainResult<ExtraCharge> {
        actor.require_administrator()?;
        let charge = ExtraCharge::new(id, name, basis, price)?;
        if !self.billing.update_charge(&charge).await? {
            return Err(DomainError::not_found("Charge", id.to_string()));
        }
        Ok(charge)
    }

    pub async fn delete_charge(&self, actor: &Actor, id: Uuid) -> DomainResult<()> {
        actor.require_administrator()?;
        self.billing.delete_charge(id).await
    }

    /// The month's money at a glance. `None` before the first rate, when there is no currency.
    pub async fn summary(
        &self,
        actor: &Actor,
        month: Option<Month>,
    ) -> DomainResult<Option<BillingSummary>> {
        actor.require_committee()?;
        let today = self.today();
        let month = month.unwrap_or_else(|| Month::containing(today));
        let Some(rate) = self.billing.rate(month).await? else {
            return Ok(None);
        };
        self.billing
            .summary(month, &rate.currency, today)
            .await
            .map(Some)
    }

    /// How every home stands. `late` counts bills from `since` on.
    pub async fn homes(
        &self,
        actor: &Actor,
        since: Option<Month>,
    ) -> DomainResult<Vec<HomeStanding>> {
        actor.require_committee()?;
        let today = self.today();
        match self.billing.rate(Month::containing(today)).await? {
            Some(rate) => self.billing.homes(since, &rate.currency, today).await,
            None => Ok(Vec::new()),
        }
    }

    /// What [`issue`](Self::issue) would do now.
    pub async fn preview(
        &self,
        actor: &Actor,
        month: Month,
        due_on: Option<Date>,
    ) -> DomainResult<IssuePreview> {
        actor.require_administrator()?;
        let draft = self.draft(month, due_on).await?;
        let amounts = || draft.bills.iter().map(|(bill, _)| bill.amount);
        Ok(IssuePreview {
            homes: u32::try_from(draft.bills.len()).unwrap_or(u32::MAX),
            amount: amounts().sum(),
            smallest: amounts().min().unwrap_or(0),
            largest: amounts().max().unwrap_or(0),
            currency: draft.currency,
            due_on: draft.due_on,
        })
    }

    /// Bills every household in use that has no standing bill for `month`. Running it again only
    /// bills the households that were added, or whose bill was voided, since. Without `due_on`,
    /// the terms decide.
    pub async fn issue(
        &self,
        actor: &Actor,
        month: Month,
        due_on: Option<Date>,
    ) -> DomainResult<IssueSummary> {
        actor.require_administrator()?;
        let draft = self.draft(month, due_on).await?;
        let mut bills = Vec::new();
        let mut notifications = Vec::new();
        for (bill, members) in draft.bills {
            let now = bill.issued_at;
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

    async fn draft(&self, month: Month, due_on: Option<Date>) -> DomainResult<Draft> {
        let rate = self.billing.rate(month).await?.ok_or_else(|| {
            DomainError::business_rule(
                format!("Set a maintenance rate for {month} or an earlier month first."),
                "RATE_MISSING",
            )
        })?;
        let terms = self.billing.terms().await?;
        let today = self.today();
        let due_on = due_on.unwrap_or_else(|| terms.due_on(month, today));
        if due_on < today {
            return Err(
                DomainError::validation("Choose a due date that has not passed.")
                    .with_field("dueOn"),
            );
        }
        let run = IssueRun {
            month,
            due_on,
            late_fee: terms.late_fee,
            now: self.clock.now(),
        };
        let charges = self.billing.charges().await?;
        let unbilled = self.billing.unbilled(month).await?;
        Ok(Draft {
            bills: unbilled
                .into_iter()
                .map(|(home, members)| (Bill::issue(&home, &rate, &charges, run), members))
                .collect(),
            currency: rate.currency,
            due_on,
        })
    }

    /// The committee sees every bill, residents those of their households.
    pub async fn list(
        &self,
        actor: &Actor,
        household_id: Option<Uuid>,
        month: Option<Month>,
        standing: Option<Standing>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Bill>> {
        let households = if actor.on_committee() {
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
            .list(
                &BillFilter {
                    households,
                    month,
                    standing,
                },
                page,
            )
            .await
    }

    /// Notes down that the household paid, on `paid_on` or today. No money moves.
    pub async fn pay(
        &self,
        actor: &Actor,
        id: Uuid,
        paid_on: Option<Date>,
        method: PaymentMethod,
        waive_late_fee: bool,
    ) -> DomainResult<Bill> {
        actor.require_administrator()?;
        let bill = self.get(actor, id).await?;
        let today = self.today();
        let paid_on = paid_on.unwrap_or(today);
        let payment = bill.pay(paid_on, method, waive_late_fee, today, self.clock.now())?;
        if !self.billing.pay(id, &payment).await? {
            return Err(closed());
        }
        self.get(actor, id).await
    }

    /// Takes back a payment that was noted down by mistake.
    pub async fn unpay(&self, actor: &Actor, id: Uuid) -> DomainResult<Bill> {
        actor.require_administrator()?;
        self.get(actor, id).await?;
        if !self.billing.unpay(id).await? {
            return Err(DomainError::business_rule(
                "This bill is not paid.",
                "BILL_NOT_PAID",
            ));
        }
        self.get(actor, id).await
    }

    /// Reminds the household of an unpaid bill, once a day at most.
    pub async fn remind(&self, actor: &Actor, id: Uuid) -> DomainResult<Bill> {
        actor.require_administrator()?;
        let bill = self.get(actor, id).await?;
        if bill.owed(self.today()) == 0 {
            return Err(closed());
        }
        let now = self.clock.now();
        let since = now - REMINDER_PAUSE_HOURS.hours();
        if !self.billing.remind(id, since, now).await? {
            return Err(DomainError::business_rule(
                "This household was reminded in the last 24 hours, or nobody lives there.",
                "REMINDED_ALREADY",
            ));
        }
        self.get(actor, id).await
    }

    /// Reminds households whose bill is due soon, as the terms say.
    pub async fn remind_due(&self) -> DomainResult<u64> {
        let now = self.clock.now();
        let issued_before = now - REMINDER_PAUSE_HOURS.hours();
        self.billing
            .remind_due(self.today(), issued_before, now)
            .await
    }

    pub async fn get(&self, actor: &Actor, id: Uuid) -> DomainResult<Bill> {
        let missing = || DomainError::not_found("Bill", id.to_string());
        let bill = self.billing.get(id).await?.ok_or_else(missing)?;
        if !actor.on_committee() {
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
            return Err(closed());
        }
        self.get(actor, id).await
    }
}

/// The bills a run would save, each with the members to tell.
struct Draft {
    bills: Vec<(Bill, Vec<Uuid>)>,
    currency: String,
    due_on: Date,
}

fn closed() -> DomainError {
    DomainError::business_rule("This bill is paid or withdrawn already.", "BILL_CLOSED")
}
