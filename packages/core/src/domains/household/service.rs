use std::collections::HashMap;
use std::sync::Arc;

use uuid::Uuid;

use crate::domains::household::entities::{
    Home, Household, HouseholdChange, HouseholdDetails, Membership, RegisteredHome,
};
use crate::domains::household::repository::HouseholdRepository;
use crate::domains::household::residency::Residency;
use crate::ports::accounts::Accounts;
use crate::ports::clock::Clock;
use crate::shared::actor::{Actor, Role};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

pub struct HouseholdService {
    households: Arc<dyn HouseholdRepository>,
    residency: Residency,
    accounts: Arc<dyn Accounts>,
    clock: Arc<dyn Clock>,
}

impl HouseholdService {
    pub fn new(
        households: Arc<dyn HouseholdRepository>,
        accounts: Arc<dyn Accounts>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            residency: Residency::new(Arc::clone(&households)),
            households,
            accounts,
            clock,
        }
    }

    /// The caller's own households.
    pub async fn homes(&self, actor: &Actor) -> DomainResult<Vec<Home>> {
        self.residency.homes(actor).await
    }

    pub async fn list(
        &self,
        actor: &Actor,
        archived: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Household>> {
        actor.require_administrator()?;
        self.households.list(archived, page).await
    }

    /// Households in use by label. `query` matches a part of the label or of a resident's name.
    pub async fn registry(
        &self,
        actor: &Actor,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<RegisteredHome>> {
        actor.require_administrator()?;
        let homes = self.households.registry().await?;
        let members: Vec<Uuid> = homes
            .iter()
            .flat_map(|(_, members)| members.clone())
            .collect();
        let accounts = self.accounts.active(&members).await?;
        let names: HashMap<Uuid, String> = accounts
            .into_iter()
            .map(|account| (account.id, account.name))
            .collect();
        // Names are sealed in the database, so they are searched here.
        let query = query.unwrap_or_default();
        let found: Vec<RegisteredHome> = homes
            .into_iter()
            .map(|(household, members)| RegisteredHome {
                household,
                residents: members
                    .iter()
                    .filter_map(|id| names.get(id).cloned())
                    .collect(),
            })
            .filter(|home| {
                home.residents
                    .iter()
                    .chain([&home.household.label])
                    .any(|text| text.to_lowercase().contains(query))
            })
            .collect();
        Ok(PaginatedResult {
            total: found.len() as u64,
            items: found
                .into_iter()
                .skip(page.offset as usize)
                .take(page.limit as usize)
                .collect(),
        })
    }

    /// The households a visitor can ask for, for gate staff. Callers show the labels only: areas
    /// and members are not the gate's business.
    pub async fn choices(
        &self,
        actor: &Actor,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Household>> {
        actor.require_staff()?;
        self.households.list(false, page).await
    }

    pub async fn get(&self, actor: &Actor, id: Uuid) -> DomainResult<HouseholdDetails> {
        actor.require_administrator()?;
        let household = self.find(id).await?;
        let mut members = self.households.members(id).await?;
        let ids: Vec<Uuid> = members.iter().map(|member| member.user_id).collect();
        let accounts = self.accounts.active(&ids).await?;
        for member in &mut members {
            member.name = accounts
                .iter()
                .find(|account| account.id == member.user_id)
                .map(|account| account.name.clone());
        }
        Ok(HouseholdDetails { household, members })
    }

    pub async fn create(&self, actor: &Actor, label: &str, area: u32) -> DomainResult<Household> {
        actor.require_administrator()?;
        let household = Household::new(label, area, self.clock.now())?;
        if !self.households.insert(&household).await? {
            return Err(DomainError::business_rule(
                "Another household has this label.",
                "LABEL_TAKEN",
            ));
        }
        Ok(household)
    }

    pub async fn update(
        &self,
        actor: &Actor,
        id: Uuid,
        change: HouseholdChange,
    ) -> DomainResult<Household> {
        actor.require_administrator()?;
        let change = change.validate()?;
        self.households
            .update(id, &change, self.clock.now())
            .await?
            .ok_or_else(|| missing(id))
    }

    /// Adds a member, or changes how one belongs to the home.
    pub async fn save_member(
        &self,
        actor: &Actor,
        id: Uuid,
        user_id: Uuid,
        membership: Membership,
    ) -> DomainResult<()> {
        actor.require_administrator()?;
        self.find(id).await?;
        let accounts = self.accounts.active(&[user_id]).await?;
        let account = accounts
            .first()
            .ok_or_else(|| DomainError::not_found("User", user_id.to_string()))?;
        if account.role == Role::Gate {
            return Err(DomainError::business_rule(
                "Gate staff cannot belong to a household. Change their role first.",
                "GATE_STAFF_NOT_RESIDENT",
            ));
        }
        self.households
            .save_member(id, user_id, membership, self.clock.now())
            .await
    }

    pub async fn remove_member(&self, actor: &Actor, id: Uuid, user_id: Uuid) -> DomainResult<()> {
        actor.require_administrator()?;
        if self.households.remove_member(id, user_id).await? {
            Ok(())
        } else {
            Err(DomainError::not_found("Member", user_id.to_string()))
        }
    }

    async fn find(&self, id: Uuid) -> DomainResult<Household> {
        self.households.get(id).await?.ok_or_else(|| missing(id))
    }
}

fn missing(id: Uuid) -> DomainError {
    DomainError::not_found("Household", id.to_string())
}
