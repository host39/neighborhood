use std::sync::Arc;

use jiff::ToSpan;
use jiff::tz::TimeZone;
use uuid::Uuid;

use crate::domains::gate::entities::{
    Photo, RequestFilter, RequestStatus, Visit, VisitFilter, VisitorKind, VisitorRequest,
    VisitorScope,
};
use crate::domains::gate::pass::{NewPass, Pass, PassAssessment, Refusal, pass_code};
use crate::domains::gate::repository::GateRepository;
use crate::domains::household::{HouseholdRepository, Residency};
use crate::domains::notification::{NotificationKind, notify};
use crate::ports::accounts::Accounts;
use crate::ports::clock::Clock;
use crate::shared::actor::{Actor, Role};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[derive(Clone, Debug)]
pub struct GateSettings {
    /// The community's time zone, for the hours of recurring passes.
    pub zone: TimeZone,
    /// How long visits, requests and photos are kept.
    pub retention_days: u16,
}

pub struct GateService {
    gate: Arc<dyn GateRepository>,
    households: Arc<dyn HouseholdRepository>,
    residency: Residency,
    accounts: Arc<dyn Accounts>,
    clock: Arc<dyn Clock>,
    settings: GateSettings,
}

impl GateService {
    pub fn new(
        gate: Arc<dyn GateRepository>,
        households: Arc<dyn HouseholdRepository>,
        accounts: Arc<dyn Accounts>,
        clock: Arc<dyn Clock>,
        settings: GateSettings,
    ) -> Self {
        Self {
            gate,
            residency: Residency::new(Arc::clone(&households)),
            households,
            accounts,
            clock,
            settings,
        }
    }

    pub async fn create_pass(&self, actor: &Actor, input: NewPass) -> DomainResult<Pass> {
        let home = self
            .residency
            .require_home(actor, input.household_id)
            .await?;
        let now = self.clock.now();
        let pass = Pass::create(input, &home.household.label, actor.user_id, now)?;
        self.gate.insert_pass(&pass).await?;
        Ok(pass)
    }

    /// The passes of the caller's households.
    pub async fn passes(
        &self,
        actor: &Actor,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Pass>> {
        self.residency.require_resident(actor).await?;
        let homes = self.residency.homes(actor).await?;
        let households: Vec<Uuid> = homes.iter().map(|home| home.household.id).collect();
        self.gate.passes(&households, page).await
    }

    /// Anybody in the household can revoke its passes.
    pub async fn revoke_pass(&self, actor: &Actor, id: Uuid) -> DomainResult<()> {
        let missing = || DomainError::not_found("Pass", id.to_string());
        let pass = self.gate.pass(id).await?.ok_or_else(missing)?;
        let homes = self.residency.homes(actor).await?;
        if !homes
            .iter()
            .any(|home| home.household.id == pass.household_id)
        {
            return Err(missing());
        }
        // Revoking twice leaves the pass revoked, which is what was asked for.
        self.gate.revoke_pass(id, self.clock.now()).await?;
        Ok(())
    }

    /// Whether the visitor with this code may come in now. Changes nothing.
    pub async fn check_pass(&self, actor: &Actor, typed: &str) -> DomainResult<PassAssessment> {
        actor.require_staff()?;
        self.assess(typed).await
    }

    /// Lets the visitor in and records the visit, or says why not.
    pub async fn admit_pass(&self, actor: &Actor, typed: &str) -> DomainResult<PassAssessment> {
        actor.require_staff()?;
        let assessment = self.assess(typed).await?;
        let PassAssessment {
            pass: Some(pass),
            refusal: None,
        } = &assessment
        else {
            return Ok(assessment);
        };
        let visit = Visit {
            id: Uuid::now_v7(),
            household_id: pass.household_id,
            household_label: pass.household_label.clone(),
            pass_id: Some(pass.id),
            request_id: None,
            admitted_by: Some(actor.user_id),
            kind: pass.kind,
            visitor_name: pass.visitor_name.clone(),
            entered_at: self.clock.now(),
        };
        if self.gate.admit_pass(&visit).await? {
            return Ok(assessment);
        }
        // Another gate used the pass, or a resident revoked it, since it was read.
        let current = self.assess(typed).await?;
        Ok(PassAssessment {
            refusal: current.refusal.or(Some(Refusal::Used)),
            ..current
        })
    }

    /// Asks the household about a visitor without a pass.
    pub async fn request(
        &self,
        actor: &Actor,
        household_id: Uuid,
        kind: VisitorKind,
        name: &str,
        note: Option<&str>,
    ) -> DomainResult<VisitorRequest> {
        actor.require_staff()?;
        let household = self
            .households
            .get(household_id)
            .await?
            .filter(|household| household.archived_at.is_none())
            .ok_or_else(|| DomainError::not_found("Household", household_id.to_string()))?;
        let members = self.households.members(household_id).await?;
        let ids: Vec<Uuid> = members.iter().map(|member| member.user_id).collect();
        let reachable: Vec<Uuid> = self
            .accounts
            .active(&ids)
            .await?
            .into_iter()
            .filter(|account| account.role != Role::Gate)
            .map(|account| account.id)
            .collect();
        if reachable.is_empty() {
            return Err(DomainError::business_rule(
                "Nobody in this household can answer. Ask an administrator.",
                "HOUSEHOLD_EMPTY",
            ));
        }
        let now = self.clock.now();
        let request = VisitorRequest::new(household_id, &household.label, kind, name, note, now)?;
        let notifications = notify(reachable, NotificationKind::VisitorRequest, request.id, now);
        self.gate.insert_request(&request, &notifications).await?;
        Ok(request)
    }

    pub async fn add_photo(&self, actor: &Actor, id: Uuid, bytes: Vec<u8>) -> DomainResult<()> {
        actor.require_staff()?;
        let photo = Photo::new(bytes)?;
        let request = self.find_request(actor, id).await?;
        if request.status(self.clock.now()) != RequestStatus::Pending {
            return Err(DomainError::business_rule(
                "This request is not waiting for an answer any more.",
                "REQUEST_CLOSED",
            ));
        }
        self.gate.save_photo(id, &photo).await
    }

    pub async fn photo(&self, actor: &Actor, id: Uuid) -> DomainResult<Photo> {
        self.find_request(actor, id).await?;
        self.gate
            .photo(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Photo", id.to_string()))
    }

    /// Gate staff see every request, residents those for their households.
    pub async fn requests(
        &self,
        actor: &Actor,
        pending: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<(VisitorRequest, RequestStatus)>> {
        let now = self.clock.now();
        let filter = RequestFilter::new(self.scope(actor).await?, pending, now);
        let found = self.gate.requests(&filter, page).await?;
        Ok(PaginatedResult {
            items: found
                .items
                .into_iter()
                .map(|request| {
                    let status = request.status(now);
                    (request, status)
                })
                .collect(),
            total: found.total,
        })
    }

    pub async fn get_request(
        &self,
        actor: &Actor,
        id: Uuid,
    ) -> DomainResult<(VisitorRequest, RequestStatus)> {
        let request = self.find_request(actor, id).await?;
        let status = request.status(self.clock.now());
        Ok((request, status))
    }

    /// Only somebody who lives there answers, not the gate and not an administrator.
    pub async fn decide(
        &self,
        actor: &Actor,
        id: Uuid,
        approved: bool,
    ) -> DomainResult<(VisitorRequest, RequestStatus)> {
        let missing = || DomainError::not_found("Visitor request", id.to_string());
        let request = self.gate.request(id).await?.ok_or_else(missing)?;
        let scope = self.homes_scope(actor).await?;
        if !scope.includes(request.household_id, request.created_at) {
            return Err(missing());
        }
        let now = self.clock.now();
        let open = request.status(now) == RequestStatus::Pending;
        if !open || !self.gate.decide(id, approved, actor.user_id, now).await? {
            let (_, status) = self.get_request(actor, id).await?;
            return Err(DomainError::business_rule(
                "This request is not waiting for an answer any more.",
                "REQUEST_CLOSED",
            )
            .with_context("status", status.as_str()));
        }
        self.get_request(actor, id).await
    }

    /// Records that the visitor of an approved request came in.
    pub async fn admit_request(
        &self,
        actor: &Actor,
        id: Uuid,
    ) -> DomainResult<(VisitorRequest, RequestStatus)> {
        actor.require_staff()?;
        let request = self.find_request(actor, id).await?;
        let now = self.clock.now();
        let visit = Visit {
            id: Uuid::now_v7(),
            household_id: request.household_id,
            household_label: request.household_label.clone(),
            pass_id: None,
            request_id: Some(id),
            admitted_by: Some(actor.user_id),
            kind: request.kind,
            visitor_name: request.visitor_name.clone(),
            entered_at: now,
        };
        let approved = request.status(now) == RequestStatus::Approved;
        if !approved || !self.gate.admit_request(&visit).await? {
            let (_, status) = self.get_request(actor, id).await?;
            return Err(DomainError::business_rule(
                "Only an approved visitor can come in, once.",
                "REQUEST_NOT_APPROVED",
            )
            .with_context("status", status.as_str()));
        }
        self.get_request(actor, id).await
    }

    pub async fn visits(
        &self,
        actor: &Actor,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Visit>> {
        let scope = self.scope(actor).await?;
        self.gate.visits(&VisitFilter { scope }, page).await
    }

    /// Deletes what is older than the retention.
    pub async fn purge(&self) -> DomainResult<u64> {
        let hours = i64::from(self.settings.retention_days) * 24;
        self.gate.purge(self.clock.now() - hours.hours()).await
    }

    async fn assess(&self, typed: &str) -> DomainResult<PassAssessment> {
        let found = match pass_code(typed) {
            Some(code) => self.gate.find_pass(&code).await?,
            None => None,
        };
        let Some((pass, mut standing)) = found else {
            return Ok(PassAssessment {
                pass: None,
                refusal: Some(Refusal::Unknown),
            });
        };
        // A disabled account vouches for nobody.
        let maker: Vec<Uuid> = pass.created_by.into_iter().collect();
        standing.vouched &= !self.accounts.active(&maker).await?.is_empty();
        let refusal = pass.refusal(standing, self.clock.now(), &self.settings.zone);
        Ok(PassAssessment {
            pass: Some(pass),
            refusal,
        })
    }

    async fn find_request(&self, actor: &Actor, id: Uuid) -> DomainResult<VisitorRequest> {
        let scope = self.scope(actor).await?;
        self.gate
            .request(id)
            .await?
            .filter(|request| scope.includes(request.household_id, request.created_at))
            .ok_or_else(|| DomainError::not_found("Visitor request", id.to_string()))
    }

    async fn scope(&self, actor: &Actor) -> DomainResult<VisitorScope> {
        if actor.is_staff() {
            return Ok(VisitorScope::Everybody);
        }
        self.residency.require_resident(actor).await?;
        self.homes_scope(actor).await
    }

    async fn homes_scope(&self, actor: &Actor) -> DomainResult<VisitorScope> {
        let homes = self.residency.homes(actor).await?;
        Ok(VisitorScope::Homes(
            homes
                .iter()
                .map(|home| (home.household.id, home.since))
                .collect(),
        ))
    }
}
