use std::sync::Arc;

use jiff::ToSpan;
use uuid::Uuid;

use crate::domains::notification::entities::Notification;
use crate::domains::notification::repository::NotificationRepository;
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

const KEPT_HOURS: i64 = 90 * 24;
const READ_MAX: usize = 100;

pub struct NotificationService {
    notifications: Arc<dyn NotificationRepository>,
    clock: Arc<dyn Clock>,
}

impl NotificationService {
    pub fn new(notifications: Arc<dyn NotificationRepository>, clock: Arc<dyn Clock>) -> Self {
        Self {
            notifications,
            clock,
        }
    }

    pub async fn list(
        &self,
        actor: &Actor,
        unread: bool,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Notification>> {
        self.notifications.list(actor.user_id, unread, page).await
    }

    pub async fn read(&self, actor: &Actor, ids: Option<&[Uuid]>) -> DomainResult<()> {
        if ids.is_some_and(|ids| ids.len() > READ_MAX) {
            return Err(
                DomainError::validation(format!("Send at most {READ_MAX} ids.")).with_field("ids"),
            );
        }
        self.notifications
            .read(actor.user_id, ids, self.clock.now())
            .await
    }

    /// Deletes notifications older than 90 days.
    pub async fn purge(&self) -> DomainResult<u64> {
        let before = self.clock.now() - KEPT_HOURS.hours();
        self.notifications.purge(before).await
    }
}
