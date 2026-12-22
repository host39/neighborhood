use std::collections::HashSet;
use std::sync::Arc;

use jiff::ToSpan;
use uuid::Uuid;

use crate::domains::gate::ANSWER_MINUTES;
use crate::domains::push::entities::{PushAlert, PushSubscription};
use crate::domains::push::repository::PushRepository;
use crate::domains::push::sender::{Delivery, PushSender};
use crate::ports::accounts::Accounts;
use crate::ports::clock::Clock;
use crate::shared::actor::Actor;
use crate::shared::errors::{DomainError, DomainResult};

const DEVICES_MAX: u32 = 10;
/// Clients register again when they open. A device that did not for this long is forgotten; no
/// session lasts longer either.
const KEPT_HOURS: i64 = 90 * 24;

pub struct PushService {
    devices: Arc<dyn PushRepository>,
    accounts: Arc<dyn Accounts>,
    clock: Arc<dyn Clock>,
    /// `None` while push is not set up.
    sender: Option<Arc<dyn PushSender>>,
}

impl PushService {
    pub fn new(
        devices: Arc<dyn PushRepository>,
        accounts: Arc<dyn Accounts>,
        clock: Arc<dyn Clock>,
        sender: Option<Arc<dyn PushSender>>,
    ) -> Self {
        Self {
            devices,
            accounts,
            clock,
            sender,
        }
    }

    /// The key a device subscribes with, `None` while push is not set up.
    pub fn public_key(&self) -> Option<&str> {
        self.sender.as_deref().map(PushSender::public_key)
    }

    pub async fn subscribe(
        &self,
        actor: &Actor,
        endpoint: &str,
        public_key: &[u8],
        secret: &[u8],
    ) -> DomainResult<()> {
        let sender = self.sender.as_deref().ok_or_else(|| {
            DomainError::business_rule("Push is not set up on this server.", "PUSH_OFF")
        })?;
        let now = self.clock.now();
        let device = PushSubscription::new(actor.user_id, endpoint, public_key, secret, now)?;
        if !sender.accepts(endpoint) {
            return Err(
                DomainError::validation("This server does not send to this push service.")
                    .with_field("endpoint"),
            );
        }
        self.devices.register(&device, DEVICES_MAX).await
    }

    /// Without an endpoint, none of the caller's devices is told any more.
    pub async fn unsubscribe(&self, actor: &Actor, endpoint: Option<&str>) -> DomainResult<()> {
        self.devices.forget(actor.user_id, endpoint).await
    }

    /// The alerts to send now, for every device of everybody a visitor still waits for. Nobody
    /// is told twice about the same visitor.
    pub async fn due(&self) -> DomainResult<Vec<PushAlert>> {
        let now = self.clock.now();
        let window = ANSWER_MINUTES.minutes();
        let waiting = self.devices.claim(now - window, now).await?;
        if waiting.is_empty() {
            return Ok(Vec::new());
        }
        let users: HashSet<Uuid> = waiting.iter().map(|(user_id, _)| *user_id).collect();
        let users: Vec<Uuid> = users.into_iter().collect();
        let active: Vec<Uuid> = self
            .accounts
            .active(&users)
            .await?
            .into_iter()
            .map(|account| account.id)
            .collect();
        let devices = self.devices.subscriptions(&active).await?;
        Ok(waiting
            .iter()
            .flat_map(|(user_id, since)| {
                devices
                    .iter()
                    .filter(move |device| device.user_id == *user_id)
                    .map(move |device| PushAlert {
                        subscription: device.clone(),
                        expires_at: *since + window,
                    })
            })
            .collect())
    }

    /// Sends one alert and forgets a device that is gone.
    pub async fn send(&self, alert: &PushAlert) -> DomainResult<Delivery> {
        let now = self.clock.now();
        let Some(sender) = self.sender.as_deref().filter(|_| now < alert.expires_at) else {
            return Ok(Delivery::Refused);
        };
        let delivery = sender.send(alert, now).await;
        if delivery == Delivery::Gone {
            self.devices.remove(alert.subscription.id).await?;
        }
        Ok(delivery)
    }

    /// Deletes devices nobody registered again for 90 days.
    pub async fn purge(&self) -> DomainResult<u64> {
        self.devices
            .purge(self.clock.now() - KEPT_HOURS.hours())
            .await
    }
}
