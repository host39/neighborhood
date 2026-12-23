use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use uuid::Uuid;

use crate::domains::household::Residency;
use crate::domains::notification::{NotificationKind, notify};
use crate::domains::ticket::entities::{
    NewTicket, Ticket, TicketCategory, TicketChange, TicketDetails, TicketFilter, TicketPart,
    TicketScope, TicketStatus,
};
use crate::domains::ticket::repository::TicketRepository;
use crate::ports::accounts::Accounts;
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

/// A ticket is between the person who raised it, the committee and whoever it is assigned to.
pub struct TicketService {
    tickets: Arc<dyn TicketRepository>,
    residency: Residency,
    accounts: Arc<dyn Accounts>,
    clock: Arc<dyn Clock>,
}

impl TicketService {
    pub fn new(
        tickets: Arc<dyn TicketRepository>,
        residency: Residency,
        accounts: Arc<dyn Accounts>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            tickets,
            residency,
            accounts,
            clock,
        }
    }

    /// Urgent ones that still need somebody come first.
    pub async fn list(
        &self,
        actor: &Actor,
        status: Option<TicketStatus>,
        category: Option<TicketCategory>,
        unresolved: bool,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<(PaginatedResult<Ticket>, HashMap<Uuid, String>)> {
        self.require_access(actor).await?;
        let filter = TicketFilter {
            scope: if actor.on_committee() {
                TicketScope::Everybody
            } else if actor.on_help_desk() {
                TicketScope::Involved(actor.user_id)
            } else {
                TicketScope::Author(actor.user_id)
            },
            status,
            category,
            unresolved,
            query: query.map(str::to_owned),
        };
        let found = self.tickets.list(&filter, page).await?;
        let names = self
            .names(
                found
                    .items
                    .iter()
                    .flat_map(|ticket| [Some(ticket.author_id), ticket.assignee_id]),
            )
            .await?;
        Ok((found, names))
    }

    pub async fn get(&self, actor: &Actor, id: Uuid) -> DomainResult<TicketDetails> {
        let ticket = self.find(actor, id).await?;
        let updates = self.tickets.updates(id).await?;
        let people = updates
            .iter()
            .flat_map(|update| [update.author_id, update.assignee_id.flatten()])
            .chain([Some(ticket.author_id), ticket.assignee_id]);
        let names = self.names(people).await?;
        Ok(TicketDetails {
            ticket,
            updates,
            names,
        })
    }

    pub async fn open(&self, actor: &Actor, input: &NewTicket) -> DomainResult<TicketDetails> {
        let home = self
            .residency
            .require_home(actor, input.household_id)
            .await?;
        let now = self.clock.now();
        let ticket = Ticket::open(input, &home.household.label, actor.user_id, now)?;
        let recipients = self.committee(actor).await?;
        let notifications = notify(recipients, NotificationKind::Ticket, ticket.id, now);
        self.tickets.insert(&ticket, &notifications).await?;
        self.get(actor, ticket.id).await
    }

    pub async fn update(
        &self,
        actor: &Actor,
        id: Uuid,
        change: &TicketChange,
    ) -> DomainResult<TicketDetails> {
        let ticket = self.find(actor, id).await?;
        let now = self.clock.now();
        let part = part(actor, &ticket);
        let update = ticket.update(actor.user_id, part, change, now)?;
        let assignee = update.assignee_id.flatten();
        if let Some(assignee) = assignee {
            let accounts = self.accounts.active(&[assignee]).await?;
            if !accounts.iter().any(|account| account.role.on_help_desk()) {
                return Err(DomainError::validation(
                    "Choose an administrator, somebody on the committee or maintenance staff.",
                )
                .with_field("assigneeId"));
            }
        }
        let mut recipients: HashSet<Uuid> = assignee.into_iter().collect();
        let answered =
            update.status.is_some() || update.body.is_some() || update.assignee_id.is_some();
        if answered {
            recipients.insert(ticket.author_id);
        }
        if update.status.is_some() || update.body.is_some() {
            recipients.extend(ticket.assignee_id);
        }
        if part == TicketPart::Author && update.status == Some(TicketStatus::Open) {
            recipients.extend(self.committee(actor).await?);
        }
        recipients.remove(&actor.user_id);
        let notifications = notify(recipients, NotificationKind::Ticket, id, now);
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

    /// The committee, to tell about a ticket the caller raised.
    async fn committee(&self, actor: &Actor) -> DomainResult<Vec<Uuid>> {
        let watchers = self.tickets.watchers().await?;
        let accounts = self.accounts.active(&watchers).await?;
        Ok(accounts
            .into_iter()
            .map(|account| Actor {
                user_id: account.id,
                role: account.role,
            })
            .filter(|account| account.on_committee() && account.user_id != actor.user_id)
            .map(|account| account.user_id)
            .collect())
    }

    async fn find(&self, actor: &Actor, id: Uuid) -> DomainResult<Ticket> {
        self.require_access(actor).await?;
        self.tickets
            .get(id)
            .await?
            .filter(|ticket| {
                actor.on_committee() || ticket.author_id == actor.user_id || assigned(actor, ticket)
            })
            .ok_or_else(|| DomainError::not_found("Ticket", id.to_string()))
    }

    /// Residents, and the help desk wherever they live.
    async fn require_access(&self, actor: &Actor) -> DomainResult<()> {
        if actor.on_help_desk() {
            return Ok(());
        }
        self.residency.require_resident(actor).await
    }

    async fn names(
        &self,
        ids: impl IntoIterator<Item = Option<Uuid>>,
    ) -> DomainResult<HashMap<Uuid, String>> {
        let ids: HashSet<Uuid> = ids.into_iter().flatten().collect();
        let ids: Vec<Uuid> = ids.into_iter().collect();
        let accounts = self.accounts.active(&ids).await?;
        Ok(accounts
            .into_iter()
            .map(|account| (account.id, account.name))
            .collect())
    }
}

/// Somebody who lost their duty keeps no rights from tickets that still name them.
fn assigned(actor: &Actor, ticket: &Ticket) -> bool {
    actor.on_help_desk() && ticket.assignee_id == Some(actor.user_id)
}

fn part(actor: &Actor, ticket: &Ticket) -> TicketPart {
    if actor.on_committee() {
        TicketPart::Committee
    } else if assigned(actor, ticket) {
        TicketPart::Assignee
    } else {
        TicketPart::Author
    }
}
