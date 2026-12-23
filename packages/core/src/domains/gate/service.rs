use std::sync::Arc;

use jiff::civil::{Date, Weekday};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use uuid::Uuid;

use crate::domains::gate::desk::{GateSummary, warning};
use crate::domains::gate::entities::{
    ANSWER_MINUTES, Answer, Decision, NewRequest, Photo, RequestFilter, RequestStatus, RequestView,
    Visit, VisitFilter, VisitorKind, VisitorRequest, VisitorScope,
};
use crate::domains::gate::pass::{
    ExpectedVisitor, NewPass, Pass, PassAssessment, PassKey, Refusal, pass_code,
};
use crate::domains::gate::repository::{GateDeskRepository, GateRepository};
use crate::domains::household::{HouseholdRepository, Residency};
use crate::domains::notification::{NotificationKind, notify};
use crate::ports::accounts::Accounts;
use crate::ports::clock::Clock;
use crate::shared::actor::{Actor, Role};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

/// Somebody who came in longer ago is not counted as inside any more: not every gate notes who
/// leaves.
const INSIDE_HOURS: i64 = 24;

#[derive(Clone, Debug)]
pub struct GateSettings {
    /// The community's time zone, for the hours of recurring passes.
    pub zone: TimeZone,
    /// How long visits, requests and photos are kept.
    pub retention_days: u16,
}

pub struct GateService {
    gate: Arc<dyn GateRepository>,
    desk: Arc<dyn GateDeskRepository>,
    households: Arc<dyn HouseholdRepository>,
    residency: Residency,
    accounts: Arc<dyn Accounts>,
    clock: Arc<dyn Clock>,
    settings: GateSettings,
}

impl GateService {
    pub fn new(
        gate: Arc<dyn GateRepository>,
        desk: Arc<dyn GateDeskRepository>,
        households: Arc<dyn HouseholdRepository>,
        accounts: Arc<dyn Accounts>,
        clock: Arc<dyn Clock>,
        settings: GateSettings,
    ) -> Self {
        Self {
            gate,
            desk,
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
    pub async fn check_pass(
        &self,
        actor: &Actor,
        key: PassKey<'_>,
    ) -> DomainResult<PassAssessment> {
        actor.require_staff()?;
        self.assess(key).await
    }

    /// Who has a pass for today, by the time it starts to work.
    pub async fn expected(&self, actor: &Actor) -> DomainResult<Vec<ExpectedVisitor>> {
        actor.require_staff()?;
        let now = self.clock.now();
        let (day, from, until) = self.today(now)?;
        let found = self.gate.expected(day, from, until).await?;
        let watched = self.desk.watch_list().await?;
        let makers: Vec<Uuid> = found
            .iter()
            .filter_map(|(pass, _)| pass.created_by)
            .collect();
        let active = self.accounts.active(&makers).await?;
        let zone = &self.settings.zone;
        let mut expected: Vec<ExpectedVisitor> = found
            .into_iter()
            .filter(|(pass, _)| {
                active
                    .iter()
                    .any(|account| Some(account.id) == pass.created_by)
            })
            .map(|(pass, arrived_at)| ExpectedVisitor {
                warning: warning(&watched, &pass.visitor_name, None),
                pass,
                arrived_at,
            })
            .filter(|visitor| visitor.is_current(now, zone))
            .collect();
        expected.sort_by_key(|visitor| visitor.from(zone));
        Ok(expected)
    }

    pub async fn summary(&self, actor: &Actor) -> DomainResult<GateSummary> {
        let expected = self.expected(actor).await?;
        let now = self.clock.now();
        let (_, today, _) = self.today(now)?;
        let [inside, waiting, denied] = self
            .gate
            .tally(
                now - INSIDE_HOURS.hours(),
                now - ANSWER_MINUTES.minutes(),
                today,
            )
            .await?;
        let missing = expected
            .iter()
            .filter(|visitor| visitor.arrived_at.is_none());
        Ok(GateSummary {
            inside,
            waiting,
            denied,
            expected: missing.count() as u64,
        })
    }

    /// Lets the visitor in and records the visit, or says why not.
    pub async fn admit_pass(
        &self,
        actor: &Actor,
        key: PassKey<'_>,
        gate_id: Option<Uuid>,
    ) -> DomainResult<PassAssessment> {
        actor.require_staff()?;
        self.require_gate(gate_id).await?;
        let assessment = self.assess(key).await?;
        let PassAssessment {
            pass: Some(pass),
            refusal: None,
            ..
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
            gate_id,
            admitted_by: Some(actor.user_id),
            answered_as: None,
            kind: pass.kind,
            visitor_name: pass.visitor_name.clone(),
            people: pass.people,
            entered_at: self.clock.now(),
            left_at: None,
        };
        if self.gate.admit_pass(&visit).await? {
            return Ok(assessment);
        }
        // Another gate used the pass, or a resident revoked it, since it was read.
        let current = self.assess(key).await?;
        Ok(PassAssessment {
            refusal: current.refusal.or(Some(Refusal::Used)),
            ..current
        })
    }

    /// Asks the household about a visitor without a pass.
    pub async fn request(&self, actor: &Actor, input: NewRequest) -> DomainResult<RequestView> {
        actor.require_staff()?;
        self.require_gate(input.gate_id).await?;
        let household_id = input.household_id;
        let household = self
            .households
            .get(household_id)
            .await?
            .filter(|household| household.archived_at.is_none())
            .ok_or_else(|| DomainError::not_found("Household", household_id.to_string()))?;
        let members = self.households.members(household_id).await?;
        let ids: Vec<Uuid> = members.iter().map(|member| member.user_id).collect();
        let mut reachable: Vec<Uuid> = self
            .accounts
            .active(&ids)
            .await?
            .into_iter()
            .filter(|account| account.role != Role::Gate)
            .map(|account| account.id)
            .collect();
        if !self.desk.rules().await?.ask_absent_owners {
            let absent = |id: &Uuid| {
                members
                    .iter()
                    .any(|member| member.user_id == *id && member.membership.absent)
            };
            // Somebody has to answer: an empty home asks its owner whatever the rule.
            if !reachable.iter().all(absent) {
                reachable.retain(|id| !absent(id));
            }
        }
        if reachable.is_empty() {
            return Err(DomainError::business_rule(
                "Nobody in this household can answer. Ask an administrator.",
                "HOUSEHOLD_EMPTY",
            ));
        }
        let now = self.clock.now();
        let request = VisitorRequest::new(input, &household.label, now)?;
        let notifications = notify(reachable, NotificationKind::VisitorRequest, request.id, now);
        self.gate.insert_request(&request, &notifications).await?;
        self.view(actor, request).await
    }

    /// Asks the household again, once nobody answered for as long as the rules say.
    pub async fn ring(&self, actor: &Actor, id: Uuid) -> DomainResult<RequestView> {
        actor.require_staff()?;
        let request = self.find_request(actor, id).await?;
        let now = self.clock.now();
        if request.status(now) != RequestStatus::Pending {
            return Err(self.closed(actor, id).await?);
        }
        let from = request.ring_from(self.desk.rules().await?.call_after);
        let last = request.rung_at.unwrap_or(request.created_at);
        if now < from || !self.gate.ring(id, last, now).await? {
            return Err(DomainError::business_rule(
                "Give them a moment to answer before you ring again.",
                "RING_TOO_SOON",
            ));
        }
        self.get_request(actor, id).await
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
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<RequestView>> {
        let now = self.clock.now();
        let filter = RequestFilter::new(self.scope(actor).await?, pending, query, now);
        let found = self.gate.requests(&filter, page).await?;
        Ok(PaginatedResult {
            items: self.views(actor, found.items).await?,
            total: found.total,
        })
    }

    pub async fn get_request(&self, actor: &Actor, id: Uuid) -> DomainResult<RequestView> {
        let request = self.find_request(actor, id).await?;
        self.view(actor, request).await
    }

    /// Only somebody who belongs to the home answers, not the gate and not an administrator.
    pub async fn decide(
        &self,
        actor: &Actor,
        id: Uuid,
        answer: Answer,
    ) -> DomainResult<RequestView> {
        let missing = || DomainError::not_found("Visitor request", id.to_string());
        let request = self.gate.request(id).await?.ok_or_else(missing)?;
        let homes = self.residency.homes(actor).await?;
        let home = homes
            .iter()
            .find(|home| {
                home.household.id == request.household_id && request.created_at >= home.since
            })
            .ok_or_else(missing)?;
        if answer == Answer::LeaveAtGate
            && !(request.kind == VisitorKind::Delivery && self.desk.rules().await?.leave_at_gate)
        {
            return Err(DomainError::business_rule(
                "The gate cannot keep this for you.",
                "LEAVE_AT_GATE_REFUSED",
            ));
        }
        let now = self.clock.now();
        let decision = Decision {
            answer,
            answered_as: home.membership.relation,
            by: Some(actor.user_id),
            at: now,
        };
        let open = request.status(now) == RequestStatus::Pending;
        if !open || !self.gate.decide(id, &decision).await? {
            return Err(self.closed(actor, id).await?);
        }
        self.get_request(actor, id).await
    }

    /// Records that the visitor of an approved request came in.
    pub async fn admit_request(&self, actor: &Actor, id: Uuid) -> DomainResult<RequestView> {
        actor.require_staff()?;
        let request = self.find_request(actor, id).await?;
        let now = self.clock.now();
        let visit = Visit {
            id: Uuid::now_v7(),
            household_id: request.household_id,
            household_label: request.household_label.clone(),
            pass_id: None,
            request_id: Some(id),
            gate_id: request.gate_id,
            admitted_by: Some(actor.user_id),
            answered_as: request.decision.map(|decision| decision.answered_as),
            kind: request.kind,
            visitor_name: request.visitor_name.clone(),
            people: 1,
            entered_at: now,
            left_at: None,
        };
        let approved = request.status(now) == RequestStatus::Approved;
        if !approved || !self.gate.admit_request(&visit).await? {
            let status = self.get_request(actor, id).await?.status;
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

    /// Notes that a visitor left. Doing it twice keeps the first time.
    pub async fn leave(&self, actor: &Actor, visit_id: Uuid) -> DomainResult<Visit> {
        actor.require_staff()?;
        self.gate
            .leave(visit_id, self.clock.now())
            .await?
            .ok_or_else(|| DomainError::not_found("Visit", visit_id.to_string()))
    }

    /// Deletes what is older than the retention.
    pub async fn purge(&self) -> DomainResult<u64> {
        let hours = i64::from(self.settings.retention_days) * 24;
        self.gate.purge(self.clock.now() - hours.hours()).await
    }

    async fn assess(&self, key: PassKey<'_>) -> DomainResult<PassAssessment> {
        let found = match key {
            PassKey::Id(_) => self.gate.find_pass(key).await?,
            PassKey::Code(typed) => match pass_code(typed) {
                Some(code) => self.gate.find_pass(PassKey::Code(&code)).await?,
                None => None,
            },
        };
        let Some((pass, mut standing)) = found else {
            return Ok(PassAssessment {
                pass: None,
                warning: None,
                refusal: Some(Refusal::Unknown),
            });
        };
        // A disabled account vouches for nobody.
        let maker: Vec<Uuid> = pass.created_by.into_iter().collect();
        standing.vouched &= !self.accounts.active(&maker).await?.is_empty();
        let refusal = pass.refusal(standing, self.clock.now(), &self.settings.zone);
        Ok(PassAssessment {
            warning: warning(&self.desk.watch_list().await?, &pass.visitor_name, None),
            pass: Some(pass),
            refusal,
        })
    }

    /// Today in the community: the weekday, when it started and when it ends.
    fn today(&self, now: Timestamp) -> DomainResult<(Weekday, Timestamp, Timestamp)> {
        let date = self.settings.zone.to_datetime(now).date();
        let midnight = |date: Result<Date, jiff::Error>| {
            date.and_then(|date| date.to_zoned(self.settings.zone.clone()))
                .map(|start| start.timestamp())
                .map_err(|error| DomainError::internal("core.gate.today.failed", error))
        };
        Ok((
            date.weekday(),
            midnight(Ok(date))?,
            midnight(date.tomorrow())?,
        ))
    }

    /// A gate that is open, or none: a community with one gate names none.
    async fn require_gate(&self, id: Option<Uuid>) -> DomainResult<()> {
        let Some(id) = id else { return Ok(()) };
        let gates = self.desk.gates().await?;
        if gates
            .iter()
            .any(|gate| gate.id == id && gate.closed_at.is_none())
        {
            Ok(())
        } else {
            Err(DomainError::not_found("Gate", id.to_string()))
        }
    }

    async fn closed(&self, actor: &Actor, id: Uuid) -> DomainResult<DomainError> {
        let status = self.get_request(actor, id).await?.status;
        Ok(DomainError::business_rule(
            "This request is not waiting for an answer any more.",
            "REQUEST_CLOSED",
        )
        .with_context("status", status.as_str()))
    }

    async fn view(&self, actor: &Actor, request: VisitorRequest) -> DomainResult<RequestView> {
        let mut views = self.views(actor, vec![request]).await?;
        Ok(views.remove(0))
    }

    /// Households hear nothing of the watch list.
    async fn views(
        &self,
        actor: &Actor,
        requests: Vec<VisitorRequest>,
    ) -> DomainResult<Vec<RequestView>> {
        let now = self.clock.now();
        let staff = if actor.is_staff() {
            Some((self.desk.rules().await?, self.desk.watch_list().await?))
        } else {
            None
        };
        let view = |request: VisitorRequest| {
            let status = request.status(now);
            let staff = staff.as_ref();
            RequestView {
                status,
                ring_from: staff
                    .filter(|_| status == RequestStatus::Pending)
                    .map(|(rules, _)| request.ring_from(rules.call_after)),
                warning: staff.and_then(|(_, watched)| {
                    warning(watched, &request.visitor_name, request.phone.as_deref())
                }),
                request,
            }
        };
        Ok(requests.into_iter().map(view).collect())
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
