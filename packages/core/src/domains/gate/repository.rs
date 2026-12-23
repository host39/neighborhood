use async_trait::async_trait;
use jiff::Timestamp;
use jiff::civil::Weekday;
use uuid::Uuid;

use crate::domains::gate::desk::{Gate, GateChange, GateRules, WatchEntry};
use crate::domains::gate::entities::{
    Decision, Photo, RequestFilter, Visit, VisitFilter, VisitorRequest,
};
use crate::domains::gate::pass::{Pass, PassKey, PassStanding};
use crate::domains::notification::Notification;
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait GateRepository: Send + Sync {
    async fn insert_pass(&self, pass: &Pass) -> DomainResult<()>;

    /// Passes of `households` whose maker still lives there, newest first.
    async fn passes(
        &self,
        households: &[Uuid],
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Pass>>;

    async fn pass(&self, id: Uuid) -> DomainResult<Option<Pass>>;

    /// The code in the form it is stored.
    async fn find_pass(&self, key: PassKey<'_>) -> DomainResult<Option<(Pass, PassStanding)>>;

    /// Passes that work on `day`, which runs from `from` to `until`, or let somebody in on it, with
    /// the last visit then. Those of people who moved out are left out.
    async fn expected(
        &self,
        day: Weekday,
        from: Timestamp,
        until: Timestamp,
    ) -> DomainResult<Vec<(Pass, Option<Timestamp>)>>;

    /// `false` when it was revoked already.
    async fn revoke_pass(&self, id: Uuid, now: Timestamp) -> DomainResult<bool>;

    /// Records a visit on a pass, unless it was revoked, or it lets one visit in and somebody came
    /// in with it before, even when two gates try at once. `false` when nothing was recorded.
    async fn admit_pass(&self, visit: &Visit) -> DomainResult<bool>;

    async fn insert_request(
        &self,
        request: &VisitorRequest,
        notifications: &[Notification],
    ) -> DomainResult<()>;

    /// Newest first.
    async fn requests(
        &self,
        filter: &RequestFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<VisitorRequest>>;

    async fn request(&self, id: Uuid) -> DomainResult<Option<VisitorRequest>>;

    async fn save_photo(&self, request_id: Uuid, photo: &Photo) -> DomainResult<()>;

    async fn photo(&self, request_id: Uuid) -> DomainResult<Option<Photo>>;

    /// The first answer counts: `false` when somebody answered before.
    async fn decide(&self, id: Uuid, decision: &Decision) -> DomainResult<bool>;

    /// Tells everybody who was asked again, on their devices too. `false` when the request has an
    /// answer or the gate rang after `quiet_since`.
    async fn ring(&self, id: Uuid, quiet_since: Timestamp, now: Timestamp) -> DomainResult<bool>;

    /// Records the visit of an approved request. `false` when it was recorded already.
    async fn admit_request(&self, visit: &Visit) -> DomainResult<bool>;

    /// Newest first.
    async fn visits(
        &self,
        filter: &VisitFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Visit>>;

    /// `None` when there is no such visit. The first time counts.
    async fn leave(&self, visit_id: Uuid, now: Timestamp) -> DomainResult<Option<Visit>>;

    /// How many visitors who entered after `entered_since` are inside, how many requests made
    /// after `pending_since` wait, and how many were denied from `denied_since` on.
    async fn tally(
        &self,
        entered_since: Timestamp,
        pending_since: Timestamp,
        denied_since: Timestamp,
    ) -> DomainResult<[u64; 3]>;

    /// Deletes visits, requests with their photos, and passes that ended, all from before
    /// `before`.
    async fn purge(&self, before: Timestamp) -> DomainResult<u64>;
}

#[async_trait]
pub trait GateDeskRepository: Send + Sync {
    /// By name, with the closed ones.
    async fn gates(&self) -> DomainResult<Vec<Gate>>;

    /// `false` when another gate has the name.
    async fn insert_gate(&self, gate: &Gate) -> DomainResult<bool>;

    /// `None` when there is no such gate; fails with `GATE_NAME_TAKEN` when another one has the
    /// name.
    async fn update_gate(
        &self,
        id: Uuid,
        change: &GateChange,
        now: Timestamp,
    ) -> DomainResult<Option<Gate>>;

    /// The defaults when nobody set any.
    async fn rules(&self) -> DomainResult<GateRules>;

    async fn save_rules(&self, rules: &GateRules) -> DomainResult<()>;

    /// The newest first.
    async fn watch_list(&self) -> DomainResult<Vec<WatchEntry>>;

    async fn insert_watch(&self, entry: &WatchEntry) -> DomainResult<()>;

    /// `false` when there is no such entry.
    async fn remove_watch(&self, id: Uuid) -> DomainResult<bool>;
}
