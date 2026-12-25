use jiff::{Timestamp, ToSpan};
use uuid::Uuid;

use crate::domains::household::Relation;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::labels::labels;
use crate::shared::text;

const NAME_MAX: usize = 80;
const NOTE_MAX: usize = 500;
/// The gate can ring again this long after it did before.
const RING_MINUTES: i64 = 1;
/// How long a request waits for an answer.
pub(crate) const ANSWER_MINUTES: i64 = 15;
/// How long an approval lets the visitor in.
const ADMIT_MINUTES: i64 = 60;
/// Also the largest body that a route takes. A larger one needs a limit outside the guard.
const PHOTO_MAX: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisitorKind {
    Guest,
    Delivery,
    Cab,
    /// Regular help: a cleaner, a cook, a nurse.
    Help,
}

labels!(VisitorKind {
    Guest => "guest",
    Delivery => "delivery",
    Cab => "cab",
    Help => "help",
});

pub(crate) fn visitor_name(name: &str) -> DomainResult<String> {
    text::line("visitorName", name, NAME_MAX)
}

/// What a resident says about a visitor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Answer {
    LetIn,
    /// The gate takes the delivery, and nobody comes in.
    LeaveAtGate,
    Deny,
}

labels!(Answer {
    LetIn => "let_in",
    LeaveAtGate => "leave_at_gate",
    Deny => "deny",
});

/// The resident's answer to a request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    pub answer: Answer,
    /// What the person was to the home then.
    pub answered_as: Relation,
    /// `None` once the account is deleted.
    pub by: Option<Uuid>,
    pub at: Timestamp,
}

/// What gate staff and residents see.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestStatus {
    Pending,
    Approved,
    LeftAtGate,
    Denied,
    /// Nobody answered in time, or the visitor did not come in soon enough after the approval.
    Expired,
    /// The visitor came in.
    Admitted,
}

labels!(RequestStatus {
    Pending => "pending",
    Approved => "approved",
    LeftAtGate => "left_at_gate",
    Denied => "denied",
    Expired => "expired",
    Admitted => "admitted",
});

/// What gate staff enter about somebody without a pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewRequest {
    pub household_id: Uuid,
    pub gate_id: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
}

/// Somebody without a pass who waits at the gate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisitorRequest {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub gate_id: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub phone: Option<String>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    /// When the gate last asked again.
    pub rung_at: Option<Timestamp>,
    pub decision: Option<Decision>,
    pub admitted_at: Option<Timestamp>,
    pub has_photo: bool,
}

impl VisitorRequest {
    pub fn new(input: NewRequest, household_label: &str, now: Timestamp) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            household_id: input.household_id,
            household_label: household_label.to_owned(),
            gate_id: input.gate_id,
            kind: input.kind,
            visitor_name: visitor_name(&input.visitor_name)?,
            phone: text::optional_phone(input.phone.as_deref())?,
            note: text::optional_paragraph("note", input.note.as_deref(), NOTE_MAX)?,
            created_at: now,
            rung_at: None,
            decision: None,
            admitted_at: None,
            has_photo: false,
        })
    }

    pub fn status(&self, now: Timestamp) -> RequestStatus {
        if self.admitted_at.is_some() {
            return RequestStatus::Admitted;
        }
        match self.decision.map(|decision| (decision.answer, decision.at)) {
            Some((Answer::Deny, _)) => RequestStatus::Denied,
            Some((Answer::LeaveAtGate, _)) => RequestStatus::LeftAtGate,
            Some((Answer::LetIn, at)) if now < at + ADMIT_MINUTES.minutes() => {
                RequestStatus::Approved
            }
            None if now < self.created_at + ANSWER_MINUTES.minutes() => RequestStatus::Pending,
            _ => RequestStatus::Expired,
        }
    }

    /// When the gate may ask again: `call_after` minutes after it asked, and not twice in a row.
    pub fn ring_from(&self, call_after: u8) -> Timestamp {
        let waited = self.created_at + i64::from(call_after).minutes();
        self.rung_at
            .map_or(waited, |rung| waited.max(rung + RING_MINUTES.minutes()))
    }
}

/// A request as the caller sees it now.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestView {
    pub request: VisitorRequest,
    pub status: RequestStatus,
    /// For gate staff while it waits: when they may ring again.
    pub ring_from: Option<Timestamp>,
    /// For gate staff: why the visitor is on the watch list.
    pub warning: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageKind {
    Jpeg,
    Png,
    Webp,
}

labels!(ImageKind {
    Jpeg => "image/jpeg",
    Png => "image/png",
    Webp => "image/webp",
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Photo {
    pub kind: ImageKind,
    pub bytes: Vec<u8>,
}

impl Photo {
    /// Tells the kind from the bytes themselves, never from what the sender says.
    pub fn new(bytes: Vec<u8>) -> DomainResult<Self> {
        let refused = |message: &str| DomainError::validation(message).with_field("photo");
        if bytes.len() > PHOTO_MAX {
            return Err(refused("A photo can be at most 2 MB."));
        }
        let kind = if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            ImageKind::Jpeg
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            ImageKind::Png
        } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
            ImageKind::Webp
        } else {
            return Err(refused("Send the photo as JPEG, PNG or WebP."));
        };
        Ok(Self { kind, bytes })
    }
}

/// An admitted visitor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Visit {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    /// The pass they came in with, or else the approved request.
    pub pass_id: Option<Uuid>,
    pub request_id: Option<Uuid>,
    pub gate_id: Option<Uuid>,
    pub admitted_by: Option<Uuid>,
    /// As what a resident let them in. `None` for a pass.
    pub answered_as: Option<Relation>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub people: u8,
    pub entered_at: Timestamp,
    /// When the gate saw them leave.
    pub left_at: Option<Timestamp>,
}

/// Whose visitors a list shows. Residents see nothing from before they moved in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VisitorScope {
    Everybody,
    Homes(Vec<(Uuid, Timestamp)>),
}

impl VisitorScope {
    pub fn includes(&self, household_id: Uuid, at: Timestamp) -> bool {
        match self {
            Self::Everybody => true,
            Self::Homes(homes) => homes
                .iter()
                .any(|(id, since)| *id == household_id && at >= *since),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestFilter {
    pub scope: VisitorScope,
    /// Only requests without an answer, made after this time.
    pub pending_since: Option<Timestamp>,
    /// Part of the visitor's name, phone number, note or the household's label, in lowercase.
    pub query: Option<String>,
}

impl RequestFilter {
    pub fn new(scope: VisitorScope, pending: bool, query: Option<&str>, now: Timestamp) -> Self {
        Self {
            scope,
            pending_since: pending.then(|| now - ANSWER_MINUTES.minutes()),
            query: query.map(str::to_owned),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisitFilter {
    pub scope: VisitorScope,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(minutes: i64) -> Timestamp {
        Timestamp::UNIX_EPOCH + minutes.minutes()
    }

    #[test]
    fn every_state_of_a_request_looks_different() {
        let input = NewRequest {
            household_id: Uuid::now_v7(),
            gate_id: None,
            kind: VisitorKind::Delivery,
            visitor_name: "Ravi".to_owned(),
            phone: None,
            note: None,
        };
        let answered = |answer, minutes| {
            Some(Decision {
                answer,
                answered_as: Relation::Tenant,
                by: None,
                at: after(minutes),
            })
        };
        let mut request = VisitorRequest::new(input, "A-101", after(0)).expect("valid");
        assert_eq!(request.ring_from(2), after(2));
        request.rung_at = Some(after(4));
        assert_eq!(request.ring_from(2), after(5));
        assert_eq!(request.status(after(14)), RequestStatus::Pending);
        assert_eq!(request.status(after(15)), RequestStatus::Expired);

        request.decision = answered(Answer::LetIn, 10);
        assert_eq!(request.status(after(69)), RequestStatus::Approved);
        assert_eq!(request.status(after(70)), RequestStatus::Expired);
        request.admitted_at = Some(after(12));
        assert_eq!(request.status(after(500)), RequestStatus::Admitted);

        request.admitted_at = None;
        request.decision = answered(Answer::Deny, 10);
        assert_eq!(request.status(after(500)), RequestStatus::Denied);
        request.decision = answered(Answer::LeaveAtGate, 10);
        assert_eq!(request.status(after(500)), RequestStatus::LeftAtGate);
    }

    #[test]
    fn tells_photos_from_their_bytes() {
        let kind = |bytes: &[u8]| Photo::new(bytes.to_vec()).map(|photo| photo.kind);
        assert_eq!(kind(b"\xFF\xD8\xFF\xE0").expect("jpeg"), ImageKind::Jpeg);
        assert_eq!(kind(b"RIFF1234WEBPVP8 ").expect("webp"), ImageKind::Webp);
        assert!(kind(b"<svg onload=alert(1)>").is_err());
        assert!(kind(b"").is_err());
        let mut large = b"\x89PNG\r\n\x1a\n".to_vec();
        large.resize(PHOTO_MAX + 1, 0);
        assert!(Photo::new(large).is_err());
    }

    #[test]
    fn residents_see_nothing_from_before_they_moved_in() {
        let home = Uuid::now_v7();
        let scope = VisitorScope::Homes(vec![(home, after(10))]);
        assert!(scope.includes(home, after(10)));
        assert!(!scope.includes(home, after(9)));
        assert!(!scope.includes(Uuid::now_v7(), after(10)));
    }
}
