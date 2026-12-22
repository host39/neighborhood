use jiff::Timestamp;
use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::labels::labels;
use crate::shared::text;

const TITLE_MAX: usize = 120;
const BODY_MAX: usize = 5_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TicketStatus {
    Open,
    InProgress,
    Resolved,
    Closed,
}

labels!(TicketStatus {
    Open => "open",
    InProgress => "in_progress",
    Resolved => "resolved",
    Closed => "closed",
});

impl TicketStatus {
    /// What the person who raised a ticket may do with it: close it, or open it again once it is
    /// resolved or closed.
    fn resident_may_set(self, next: Self) -> bool {
        match next {
            Self::Closed => self != Self::Closed,
            Self::Open => matches!(self, Self::Resolved | Self::Closed),
            Self::InProgress | Self::Resolved => false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub author_id: Uuid,
    pub title: String,
    pub body: String,
    pub status: TicketStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Ticket {
    pub fn open(
        household_id: Uuid,
        household_label: &str,
        author_id: Uuid,
        title: &str,
        body: &str,
        now: Timestamp,
    ) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            household_id,
            household_label: household_label.to_owned(),
            author_id,
            title: text::line("title", title, TITLE_MAX)?,
            body: text::paragraph("body", body, BODY_MAX)?,
            status: TicketStatus::Open,
            created_at: now,
            updated_at: now,
        })
    }

    /// A reply, a new status, or both.
    pub fn update(
        &self,
        author_id: Uuid,
        administrator: bool,
        status: Option<TicketStatus>,
        body: Option<&str>,
        now: Timestamp,
    ) -> DomainResult<TicketUpdate> {
        let body = text::optional_paragraph("body", body, BODY_MAX)?;
        let status = status.filter(|next| *next != self.status);
        if status.is_none() && body.is_none() {
            return Err(DomainError::validation(
                "Write a reply or change the status.",
            ));
        }
        if let Some(next) = status
            && !administrator
            && !self.status.resident_may_set(next)
        {
            return Err(DomainError::forbidden(
                "You can close your ticket, or open it again once it is resolved or closed.",
            ));
        }
        Ok(TicketUpdate {
            id: Uuid::now_v7(),
            ticket_id: self.id,
            author_id: Some(author_id),
            administrator,
            status,
            body,
            created_at: now,
        })
    }
}

/// One entry of a ticket's history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketUpdate {
    pub id: Uuid,
    pub ticket_id: Uuid,
    /// `None` once the account is deleted.
    pub author_id: Option<Uuid>,
    /// Written by an administrator, rather than the person who raised the ticket.
    pub administrator: bool,
    /// The status it moved the ticket to.
    pub status: Option<TicketStatus>,
    pub body: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketDetails {
    pub ticket: Ticket,
    pub updates: Vec<TicketUpdate>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TicketFilter {
    pub author_id: Option<Uuid>,
    pub status: Option<TicketStatus>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(status: TicketStatus) -> Ticket {
        let id = Uuid::now_v7();
        let now = Timestamp::UNIX_EPOCH;
        Ticket {
            status,
            ..Ticket::open(id, "A-101", id, "Tap", "It leaks.", now).expect("valid")
        }
    }

    fn allowed(from: TicketStatus, to: TicketStatus, administrator: bool) -> bool {
        let now = Timestamp::UNIX_EPOCH;
        ticket(from)
            .update(Uuid::now_v7(), administrator, Some(to), None, now)
            .is_ok()
    }

    #[test]
    fn residents_close_and_reopen_only() {
        use TicketStatus::{Closed, InProgress, Open, Resolved};
        assert!(allowed(Open, Closed, false));
        assert!(allowed(Resolved, Open, false));
        assert!(allowed(Closed, Open, false));
        assert!(!allowed(InProgress, Open, false));
        assert!(!allowed(Open, Resolved, false));
        assert!(!allowed(Open, InProgress, false));
        assert!(allowed(Open, Resolved, true));
        assert!(allowed(Closed, InProgress, true));
    }

    #[test]
    fn an_update_says_something() {
        let ticket = ticket(TicketStatus::Open);
        let now = Timestamp::UNIX_EPOCH;
        let update = |status, body| ticket.update(ticket.author_id, false, status, body, now);
        assert!(update(None, None).is_err());
        assert!(update(None, Some(" ")).is_err());
        assert!(update(Some(TicketStatus::Open), None).is_err(), "no change");
        let reply = update(Some(TicketStatus::Open), Some("Any news?")).expect("a reply");
        assert_eq!(reply.status, None);
    }
}
