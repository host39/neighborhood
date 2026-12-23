use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::household::entities::{Home, Household, HouseholdChange, Member, Membership};
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait HouseholdRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> DomainResult<Option<Household>>;

    /// By label. Archived households are left out unless `archived`.
    async fn list(
        &self,
        archived: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Household>>;

    /// The households in use by label, each with its members.
    async fn registry(&self) -> DomainResult<Vec<(Household, Vec<Uuid>)>>;

    /// `false` when another household has the label.
    async fn insert(&self, household: &Household) -> DomainResult<bool>;

    /// Applies the fields that are set. `None` when the household does not exist; fails with
    /// `LABEL_TAKEN` when another one has the label.
    async fn update(
        &self,
        id: Uuid,
        change: &HouseholdChange,
        now: Timestamp,
    ) -> DomainResult<Option<Household>>;

    /// Members without their names.
    async fn members(&self, id: Uuid) -> DomainResult<Vec<Member>>;

    /// Adds a member, or changes how one belongs to the home.
    async fn save_member(
        &self,
        id: Uuid,
        user_id: Uuid,
        membership: Membership,
        now: Timestamp,
    ) -> DomainResult<()>;

    /// `false` when they were not a member.
    async fn remove_member(&self, id: Uuid, user_id: Uuid) -> DomainResult<bool>;

    /// The households in use that `user_id` belongs to, by label.
    async fn homes(&self, user_id: Uuid) -> DomainResult<Vec<Home>>;
}
