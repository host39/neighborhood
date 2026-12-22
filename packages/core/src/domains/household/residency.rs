use std::sync::Arc;

use uuid::Uuid;

use crate::domains::household::entities::Home;
use crate::domains::household::repository::HouseholdRepository;
use crate::shared::actor::{Actor, Role};
use crate::shared::errors::{DomainError, DomainResult};

/// Answers who lives where. Every rule about residents goes through here, so an account without a
/// household (a new sign-up, somebody who moved out) reaches nothing of the community.
#[derive(Clone)]
pub struct Residency {
    households: Arc<dyn HouseholdRepository>,
}

impl Residency {
    pub fn new(households: Arc<dyn HouseholdRepository>) -> Self {
        Self { households }
    }

    /// The caller's households. Gate staff have none, even when an administrator changed the role
    /// of somebody who still belongs to one.
    pub async fn homes(&self, actor: &Actor) -> DomainResult<Vec<Home>> {
        if actor.role == Role::Gate {
            return Ok(Vec::new());
        }
        self.households.homes(actor.user_id).await
    }

    /// Residents only.
    pub async fn require_resident(&self, actor: &Actor) -> DomainResult<()> {
        if self.homes(actor).await?.is_empty() {
            return Err(DomainError::forbidden("Only residents can do this."));
        }
        Ok(())
    }

    /// Residents, and administrators wherever they live.
    pub async fn require_community(&self, actor: &Actor) -> DomainResult<()> {
        if actor.is_administrator() {
            return Ok(());
        }
        self.require_resident(actor).await
    }

    /// Somebody who lives in `household_id`. Everybody else learns nothing about the household,
    /// not even that it exists.
    pub async fn require_home(&self, actor: &Actor, household_id: Uuid) -> DomainResult<Home> {
        self.homes(actor)
            .await?
            .into_iter()
            .find(|home| home.household.id == household_id)
            .ok_or_else(|| DomainError::not_found("Household", household_id.to_string()))
    }
}
