use jiff::{Timestamp, ToSpan};
use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::labels::labels;
use crate::shared::text;

const NAME_MAX: usize = 80;
const NOTE_MAX: usize = 500;
/// How long a request waits for an answer.
pub(crate) const ANSWER_MINUTES: i64 = 15;
/// How long an approval lets the visitor in.
const ADMIT_MINUTES: i64 = 60;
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

/// What gate staff and residents see. Only the first three are stored.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestStatus {
    Pending,
    Approved,
    Denied,
    /// Nobody answered in time, or the visitor did not come in soon enough after the approval.
    Expired,
    /// The visitor came in.
    Admitted,
}

labels!(RequestStatus {
    Pending => "pending",
    Approved => "approved",
    Denied => "denied",
    Expired => "expired",
    Admitted => "admitted",
});

/// Somebody without a pass who waits at the gate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisitorRequest {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub note: Option<String>,
    pub created_at: Timestamp,
    /// The resident's answer.
    pub approved: Option<bool>,
    pub decided_at: Option<Timestamp>,
    pub decided_by: Option<Uuid>,
    pub admitted_at: Option<Timestamp>,
    pub has_photo: bool,
}

impl VisitorRequest {
    pub fn new(
        household_id: Uuid,
        household_label: &str,
        kind: VisitorKind,
        name: &str,
        note: Option<&str>,
        now: Timestamp,
    ) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            household_id,
            household_label: household_label.to_owned(),
            kind,
            visitor_name: visitor_name(name)?,
            note: text::optional_paragraph("note", note, NOTE_MAX)?,
            created_at: now,
            approved: None,
            decided_at: None,
            decided_by: None,
            admitted_at: None,
            has_photo: false,
        })
    }

    pub fn status(&self, now: Timestamp) -> RequestStatus {
        if self.admitted_at.is_some() {
            return RequestStatus::Admitted;
        }
        match (self.approved, self.decided_at) {
            (Some(false), _) => RequestStatus::Denied,
            (Some(true), Some(decided)) if now < decided + ADMIT_MINUTES.minutes() => {
                RequestStatus::Approved
            }
            (None, _) if now < self.created_at + ANSWER_MINUTES.minutes() => RequestStatus::Pending,
            _ => RequestStatus::Expired,
        }
    }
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
    /// Largest photo in bytes.
    pub const MAX: usize = PHOTO_MAX;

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
    pub admitted_by: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub entered_at: Timestamp,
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
}

impl RequestFilter {
    pub fn new(scope: VisitorScope, pending: bool, now: Timestamp) -> Self {
        Self {
            scope,
            pending_since: pending.then(|| now - ANSWER_MINUTES.minutes()),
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
        let id = Uuid::now_v7();
        let kind = VisitorKind::Delivery;
        let mut request =
            VisitorRequest::new(id, "A-101", kind, "Ravi", None, after(0)).expect("valid");
        assert_eq!(request.status(after(14)), RequestStatus::Pending);
        assert_eq!(request.status(after(15)), RequestStatus::Expired);

        request.approved = Some(true);
        request.decided_at = Some(after(10));
        assert_eq!(request.status(after(69)), RequestStatus::Approved);
        assert_eq!(request.status(after(70)), RequestStatus::Expired);
        request.admitted_at = Some(after(12));
        assert_eq!(request.status(after(500)), RequestStatus::Admitted);

        request.admitted_at = None;
        request.approved = Some(false);
        assert_eq!(request.status(after(500)), RequestStatus::Denied);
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
