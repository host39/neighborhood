use std::sync::Arc;

use uuid::Uuid;

use crate::domains::household::Residency;
use crate::domains::notification::{NotificationKind, notify};
use crate::domains::ticket::entities::{Ticket, TicketDetails, TicketFilter, TicketStatus};
use crate::domains::ticket::repository::TicketRepository;
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

/// A ticket is between the person who raised it and the administrators.
pub struct TicketService {
    tickets: Arc<dyn TicketRepository>,
    residency: Residency,
    clock: Arc<dyn Clock>,
}

impl TicketService {
    pub fn new(
        tickets: Arc<dyn TicketRepository>,
        residency: Residency,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            tickets,
            residency,
            clock,
        }
    }

    pub async fn list(
        &self,
        actor: &Actor,
        status: Option<TicketStatus>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Ticket>> {
        self.residency.require_community(actor).await?;
        let filter = TicketFilter {
            author_id: (!actor.is_administrator()).then_some(actor.user_id),
            status,
        };
        self.tickets.list(&filter, page).await
    }

    pub async fn get(&self, actor: &Actor, id: Uuid) -> DomainResult<TicketDetails> {
        let ticket = self.find(actor, id).await?;
        let updates = self.tickets.updates(id).await?;
        Ok(TicketDetails { ticket, updates })
    }

    pub async fn open(
        &self,
        actor: &Actor,
        household_id: Uuid,
        title: &str,
        body: &str,
    ) -> DomainResult<Ticket> {
        let home = self.residency.require_home(actor, household_id).await?;
        let ticket = Ticket::open(
            household_id,
            &home.household.label,
            actor.user_id,
            title,
            body,
            self.clock.now(),
        )?;
        self.tickets.insert(&ticket).await?;
        Ok(ticket)
    }

    pub async fn update(
        &self,
        actor: &Actor,
        id: Uuid,
        status: Option<TicketStatus>,
        body: Option<&str>,
    ) -> DomainResult<TicketDetails> {
        let ticket = self.find(actor, id).await?;
        let now = self.clock.now();
        let update = ticket.update(actor.user_id, actor.is_administrator(), status, body, now)?;
        let recipient = (ticket.author_id != actor.user_id).then_some(ticket.author_id);
        let notifications = notify(recipient, NotificationKind::Ticket, id, now);
        if !self
            .tickets
            .update(&update, ticket.status, &notifications)
            .await?
        {
            return Err(DomainError::business_rule(
                "Somebody else just changed this ticket. Load it again.",
                "TICKET_CHANGED",
            ));
        }
        self.get(actor, id).await
    }

    async fn find(&self, actor: &Actor, id: Uuid) -> DomainResult<Ticket> {
        self.residency.require_community(actor).await?;
        self.tickets
            .get(id)
            .await?
            .filter(|ticket| actor.is_administrator() || ticket.author_id == actor.user_id)
            .ok_or_else(|| DomainError::not_found("Ticket", id.to_string()))
    }
}
