use jiff::Timestamp;
use uuid::Uuid;

use crate::shared::labels::labels;

/// What happened. The subject is the record it is about, for the client to open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotificationKind {
    /// A post by an administrator to everybody.
    Announcement,
    /// A post by a neighbor the person follows.
    Post,
    /// Somebody waits at the gate.
    VisitorRequest,
    /// An administrator answered or moved the person's ticket, or, for an administrator, a
    /// resident opened one or opened it again.
    Ticket,
    /// A maintenance bill was issued.
    Bill,
    /// An administrator withdrew a slot the household had reserved.
    ReservationCancelled,
}

labels!(NotificationKind {
    Announcement => "announcement",
    Post => "post",
    VisitorRequest => "visitor_request",
    Ticket => "ticket",
    Bill => "bill",
    ReservationCancelled => "reservation_cancelled",
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: NotificationKind,
    pub subject_id: Uuid,
    pub created_at: Timestamp,
    pub read_at: Option<Timestamp>,
}

/// One notification for each of `recipients`.
pub fn notify(
    recipients: impl IntoIterator<Item = Uuid>,
    kind: NotificationKind,
    subject_id: Uuid,
    now: Timestamp,
) -> Vec<Notification> {
    recipients
        .into_iter()
        .map(|user_id| Notification {
            id: Uuid::now_v7(),
            user_id,
            kind,
            subject_id,
            created_at: now,
            read_at: None,
        })
        .collect()
}
