use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::gate::entities::{Photo, RequestFilter, Visit, VisitFilter, VisitorRequest};
use crate::domains::gate::pass::{Pass, PassStanding};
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

    async fn find_pass(&self, code: &str) -> DomainResult<Option<(Pass, PassStanding)>>;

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
    async fn decide(
        &self,
        id: Uuid,
        approved: bool,
        user_id: Uuid,
        now: Timestamp,
    ) -> DomainResult<bool>;

    /// Records the visit of an approved request. `false` when it was recorded already.
    async fn admit_request(&self, visit: &Visit) -> DomainResult<bool>;

    /// Newest first.
    async fn visits(
        &self,
        filter: &VisitFilter,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Visit>>;

    /// Deletes visits, requests with their photos, and passes that ended, all from before
    /// `before`.
    async fn purge(&self, before: Timestamp) -> DomainResult<u64>;
}
