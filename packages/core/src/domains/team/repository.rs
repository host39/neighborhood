use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::team::entities::Duty;
use crate::shared::errors::DomainResult;

#[async_trait]
pub trait TeamRepository: Send + Sync {
    /// The duties among `ids`. Accounts without one are left out.
    async fn duties(&self, ids: &[Uuid]) -> DomainResult<Vec<(Uuid, Duty)>>;

    /// `None` ends the duty and the tickets assigned to the person go back to nobody.
    async fn assign(&self, user_id: Uuid, duty: Option<Duty>, now: Timestamp) -> DomainResult<()>;

    /// Every account, whatever its role.
    async fn everybody(&self) -> DomainResult<Vec<Uuid>>;
}
