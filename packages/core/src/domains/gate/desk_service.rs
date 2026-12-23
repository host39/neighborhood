use std::sync::Arc;

use uuid::Uuid;

use crate::domains::gate::desk::{Gate, GateChange, GateRules, WatchEntry};
use crate::domains::gate::repository::GateDeskRepository;
use crate::domains::household::Residency;
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};

/// How the gate works. The committee decides that; only administrators keep the watch list, which
/// names people.
pub struct GateDeskService {
    desk: Arc<dyn GateDeskRepository>,
    residency: Residency,
    clock: Arc<dyn Clock>,
}

impl GateDeskService {
    pub fn new(
        desk: Arc<dyn GateDeskRepository>,
        residency: Residency,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            desk,
            residency,
            clock,
        }
    }

    /// Closed gates too: the log still names them.
    pub async fn gates(&self, actor: &Actor) -> DomainResult<Vec<Gate>> {
        self.require_reader(actor).await?;
        self.desk.gates().await
    }

    pub async fn add_gate(&self, actor: &Actor, name: &str) -> DomainResult<Gate> {
        actor.require_committee()?;
        let gate = Gate::new(name, self.clock.now())?;
        if !self.desk.insert_gate(&gate).await? {
            return Err(DomainError::business_rule(
                "Another gate has this name.",
                "GATE_NAME_TAKEN",
            ));
        }
        Ok(gate)
    }

    pub async fn update_gate(
        &self,
        actor: &Actor,
        id: Uuid,
        change: GateChange,
    ) -> DomainResult<Gate> {
        actor.require_committee()?;
        let change = change.validate()?;
        self.desk
            .update_gate(id, &change, self.clock.now())
            .await?
            .ok_or_else(|| DomainError::not_found("Gate", id.to_string()))
    }

    /// Residents read them too, to know what they can answer.
    pub async fn rules(&self, actor: &Actor) -> DomainResult<GateRules> {
        self.require_reader(actor).await?;
        self.desk.rules().await
    }

    pub async fn set_rules(&self, actor: &Actor, rules: GateRules) -> DomainResult<GateRules> {
        actor.require_committee()?;
        let rules = rules.validate()?;
        self.desk.save_rules(&rules).await?;
        Ok(rules)
    }

    pub async fn watch_list(&self, actor: &Actor) -> DomainResult<Vec<WatchEntry>> {
        actor.require_administrator()?;
        self.desk.watch_list().await
    }

    pub async fn watch(
        &self,
        actor: &Actor,
        name: &str,
        phone: Option<&str>,
        reason: &str,
    ) -> DomainResult<WatchEntry> {
        actor.require_administrator()?;
        let entry = WatchEntry::new(name, phone, reason, actor.user_id, self.clock.now())?;
        self.desk.insert_watch(&entry).await?;
        Ok(entry)
    }

    pub async fn unwatch(&self, actor: &Actor, id: Uuid) -> DomainResult<()> {
        actor.require_administrator()?;
        if self.desk.remove_watch(id).await? {
            Ok(())
        } else {
            Err(DomainError::not_found("Watch list entry", id.to_string()))
        }
    }

    async fn require_reader(&self, actor: &Actor) -> DomainResult<()> {
        if actor.is_staff() {
            return Ok(());
        }
        self.residency.require_community(actor).await
    }
}
