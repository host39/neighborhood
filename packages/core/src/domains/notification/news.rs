use uuid::Uuid;

use crate::domains::gate::Answer;
use crate::domains::notification::entities::Notification;
use crate::shared::actor::Actor;

/// Something an open client should show at once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum News {
    Notification(Notification),
    /// A resident answered for a visitor who waits at the gate.
    VisitorAnswer {
        request_id: Uuid,
        answer: Answer,
    },
    /// Somebody wrote to a neighbor.
    Message {
        sender_id: Uuid,
        recipient_id: Uuid,
    },
}

impl News {
    /// People hear of their own notifications and conversations, and staff of every answer.
    pub fn concerns(&self, actor: &Actor) -> bool {
        match self {
            Self::Notification(notification) => notification.user_id == actor.user_id,
            Self::VisitorAnswer { .. } => actor.is_staff(),
            Self::Message {
                sender_id,
                recipient_id,
            } => [*sender_id, *recipient_id].contains(&actor.user_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;
    use crate::domains::notification::{NotificationKind, notify};
    use crate::shared::actor::Role;

    #[test]
    fn news_reaches_only_those_it_concerns() {
        let actor = |role| Actor {
            user_id: Uuid::now_v7(),
            role,
        };
        let (resident, gate) = (actor(Role::Resident), actor(Role::Gate));
        let administrator = actor(Role::Administrator);
        let subject = Uuid::now_v7();
        let own = notify(
            [resident.user_id],
            NotificationKind::VisitorRequest,
            subject,
            Timestamp::UNIX_EPOCH,
        );
        let own = News::Notification(own[0].clone());
        assert!(own.concerns(&resident));
        assert!(!own.concerns(&gate));
        assert!(!own.concerns(&administrator));

        let answer = News::VisitorAnswer {
            request_id: subject,
            answer: Answer::LetIn,
        };
        assert!(answer.concerns(&gate));
        assert!(answer.concerns(&administrator));
        assert!(!answer.concerns(&resident));

        let message = News::Message {
            sender_id: resident.user_id,
            recipient_id: Uuid::now_v7(),
        };
        assert!(message.concerns(&resident));
        assert!(!message.concerns(&gate));
        assert!(!message.concerns(&administrator));
    }
}
