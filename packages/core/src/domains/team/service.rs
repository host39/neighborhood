use std::sync::Arc;

use uuid::Uuid;

use crate::domains::team::entities::Duty;
use crate::domains::team::repository::TeamRepository;
use crate::ports::accounts::{Account, Accounts};
use crate::ports::clock::Clock;
use crate::shared::actor::{Actor, Role};
use crate::shared::errors::{DomainError, DomainResult};

pub struct TeamService {
    team: Arc<dyn TeamRepository>,
    accounts: Arc<dyn Accounts>,
    clock: Arc<dyn Clock>,
}

impl TeamService {
    pub fn new(
        team: Arc<dyn TeamRepository>,
        accounts: Arc<dyn Accounts>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            team,
            accounts,
            clock,
        }
    }

    /// Everybody a ticket can be assigned to, by name.
    pub async fn help_desk(&self, actor: &Actor) -> DomainResult<Vec<Account>> {
        actor.require_committee()?;
        let everybody = self.team.everybody().await?;
        let mut team = self.accounts.active(&everybody).await?;
        team.retain(|account| account.role.on_help_desk());
        team.sort_by_cached_key(|account| (account.name.to_lowercase(), account.id));
        Ok(team)
    }

    /// Gives an account a duty, or ends the one it has.
    pub async fn assign(
        &self,
        actor: &Actor,
        user_id: Uuid,
        duty: Option<Duty>,
    ) -> DomainResult<()> {
        actor.require_administrator()?;
        if duty.is_some() {
            let accounts = self.accounts.active(&[user_id]).await?;
            let account = accounts
                .first()
                .ok_or_else(|| DomainError::not_found("User", user_id.to_string()))?;
            if matches!(account.role, Role::Administrator | Role::Gate) {
                return Err(DomainError::business_rule(
                    "Administrators and gate staff have a role already. Change that first.",
                    "ROLE_TAKEN",
                ));
            }
        }
        self.team.assign(user_id, duty, self.clock.now()).await
    }
}
