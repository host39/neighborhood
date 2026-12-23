use std::collections::HashMap;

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
    /// For somebody outside: a vendor, a spare part.
    Waiting,
    Resolved,
    Closed,
}

labels!(TicketStatus {
    Open => "open",
    InProgress => "in_progress",
    Waiting => "waiting",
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
            Self::InProgress | Self::Waiting | Self::Resolved => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TicketCategory {
    Plumbing,
    Electrical,
    Lifts,
    Amenities,
    Cleaning,
    Security,
    Other,
}

labels!(TicketCategory {
    Plumbing => "plumbing",
    Electrical => "electrical",
    Lifts => "lifts",
    Amenities => "amenities",
    Cleaning => "cleaning",
    Security => "security",
    Other => "other",
});

/// Who changes a ticket.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TicketPart {
    /// The person who raised it.
    Author,
    /// Somebody it is assigned to who is not on the committee.
    Assignee,
    Committee,
}

/// What a resident writes to raise a ticket.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewTicket {
    pub household_id: Uuid,
    pub category: TicketCategory,
    pub urgent: bool,
    pub title: String,
    pub body: String,
}

/// `None` leaves a field as it is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TicketChange {
    pub status: Option<TicketStatus>,
    pub urgent: Option<bool>,
    /// `Some(None)` takes the ticket from whoever has it.
    pub assignee_id: Option<Option<Uuid>>,
    pub body: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub author_id: Uuid,
    pub assignee_id: Option<Uuid>,
    pub category: TicketCategory,
    pub urgent: bool,
    pub title: String,
    pub body: String,
    pub status: TicketStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Ticket {
    pub fn open(
        input: &NewTicket,
        household_label: &str,
        author_id: Uuid,
        now: Timestamp,
    ) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            household_id: input.household_id,
            household_label: household_label.to_owned(),
            author_id,
            assignee_id: None,
            category: input.category,
            urgent: input.urgent,
            title: text::line("title", &input.title, TITLE_MAX)?,
            body: text::paragraph("body", &input.body, BODY_MAX)?,
            status: TicketStatus::Open,
            created_at: now,
            updated_at: now,
        })
    }

    /// A reply, a new status, another assignee or urgency, or several of these.
    pub fn update(
        &self,
        author_id: Uuid,
        part: TicketPart,
        change: &TicketChange,
        now: Timestamp,
    ) -> DomainResult<TicketUpdate> {
        let body = text::optional_paragraph("body", change.body.as_deref(), BODY_MAX)?;
        let status = change.status.filter(|next| *next != self.status);
        let urgent = change.urgent.filter(|next| *next != self.urgent);
        let assignee_id = change.assignee_id.filter(|next| *next != self.assignee_id);
        let moved = status.is_some() || urgent.is_some() || assignee_id.is_some();
        if !moved && body.is_none() {
            return Err(DomainError::validation(
                "Write a reply or change the ticket.",
            ));
        }
        if part != TicketPart::Committee && (urgent.is_some() || assignee_id.is_some()) {
            return Err(DomainError::forbidden(
                "Only the committee assigns tickets and says how urgent they are.",
            ));
        }
        if let Some(next) = status {
            match part {
                TicketPart::Author if !self.status.resident_may_set(next) => {
                    return Err(DomainError::forbidden(
                        "You can close your ticket, or open it again once it is resolved or closed.",
                    ));
                }
                TicketPart::Assignee if next == TicketStatus::Closed => {
                    return Err(DomainError::forbidden(
                        "Mark the ticket as resolved. The resident or the committee closes it.",
                    ));
                }
                _ => {}
            }
        }
        Ok(TicketUpdate {
            id: Uuid::now_v7(),
            ticket_id: self.id,
            author_id: Some(author_id),
            help_desk: part != TicketPart::Author,
            assignee_id,
            urgent,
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
    /// Written by the help desk, rather than the person who raised the ticket.
    pub help_desk: bool,
    /// Who it was assigned to, `Some(None)` for nobody.
    pub assignee_id: Option<Option<Uuid>>,
    pub urgent: Option<bool>,
    /// The status it moved the ticket to.
    pub status: Option<TicketStatus>,
    pub body: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TicketDetails {
    pub ticket: Ticket,
    pub updates: Vec<TicketUpdate>,
    /// The names of everybody in it whose account is active.
    pub names: HashMap<Uuid, String>,
}

/// Whose tickets a list shows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TicketScope {
    #[default]
    Everybody,
    Author(Uuid),
    /// Raised by them or assigned to them.
    Involved(Uuid),
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TicketFilter {
    pub scope: TicketScope,
    pub status: Option<TicketStatus>,
    pub category: Option<TicketCategory>,
    /// Only tickets that still need somebody: neither resolved nor closed.
    pub unresolved: bool,
    /// Part of the title, the text or the household's label, in lowercase.
    pub query: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(status: TicketStatus) -> Ticket {
        let id = Uuid::now_v7();
        let now = Timestamp::UNIX_EPOCH;
        let input = NewTicket {
            household_id: id,
            category: TicketCategory::Plumbing,
            urgent: false,
            title: "Tap".to_owned(),
            body: "It leaks.".to_owned(),
        };
        Ticket {
            status,
            ..Ticket::open(&input, "A-101", id, now).expect("valid")
        }
    }

    fn changed(from: TicketStatus, part: TicketPart, change: TicketChange) -> bool {
        let now = Timestamp::UNIX_EPOCH;
        ticket(from)
            .update(Uuid::now_v7(), part, &change, now)
            .is_ok()
    }

    fn allowed(from: TicketStatus, to: TicketStatus, part: TicketPart) -> bool {
        let change = TicketChange {
            status: Some(to),
            ..TicketChange::default()
        };
        changed(from, part, change)
    }

    #[test]
    fn everybody_moves_a_ticket_only_as_far_as_their_part() {
        use TicketPart::{Assignee, Author, Committee};
        use TicketStatus::{Closed, InProgress, Open, Resolved, Waiting};
        assert!(allowed(Open, Closed, Author));
        assert!(allowed(Resolved, Open, Author));
        assert!(allowed(Closed, Open, Author));
        assert!(!allowed(InProgress, Open, Author));
        assert!(!allowed(Open, Resolved, Author));
        assert!(!allowed(Open, InProgress, Author));
        assert!(allowed(Open, Waiting, Assignee));
        assert!(allowed(Open, Resolved, Assignee));
        assert!(!allowed(Open, Closed, Assignee));
        assert!(allowed(Open, Resolved, Committee));
        assert!(allowed(Closed, InProgress, Committee));
    }

    #[test]
    fn only_the_committee_assigns_and_ranks() {
        for change in [
            TicketChange {
                urgent: Some(true),
                ..TicketChange::default()
            },
            TicketChange {
                assignee_id: Some(Some(Uuid::now_v7())),
                ..TicketChange::default()
            },
        ] {
            let by = |part| changed(TicketStatus::Open, part, change.clone());
            assert!(by(TicketPart::Committee));
            assert!(!by(TicketPart::Assignee));
            assert!(!by(TicketPart::Author));
        }
    }

    #[test]
    fn an_update_says_something() {
        let ticket = ticket(TicketStatus::Open);
        let now = Timestamp::UNIX_EPOCH;
        let update = |status, body: Option<&str>| {
            let change = TicketChange {
                status,
                body: body.map(str::to_owned),
                urgent: Some(false),
                assignee_id: Some(None),
            };
            ticket.update(ticket.author_id, TicketPart::Author, &change, now)
        };
        assert!(update(None, None).is_err());
        assert!(update(None, Some(" ")).is_err());
        assert!(update(Some(TicketStatus::Open), None).is_err(), "no change");
        let reply = update(Some(TicketStatus::Open), Some("Any news?")).expect("a reply");
        assert_eq!(reply.status, None);
    }
}
