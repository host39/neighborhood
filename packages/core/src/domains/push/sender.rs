use async_trait::async_trait;
use jiff::Timestamp;

use crate::domains::push::entities::PushAlert;

/// What became of an alert.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Delivery {
    Accepted,
    /// The device unsubscribed, or its keys do not work.
    Gone,
    /// Worth another try.
    Unavailable,
    /// Another try would end the same way.
    Refused,
}

/// Port for the push services.
#[async_trait]
pub trait PushSender: Send + Sync {
    /// The key a device subscribes with, as base64url.
    fn public_key(&self) -> &str;

    /// Whether alerts may go to this address at all.
    fn accepts(&self, endpoint: &str) -> bool;

    async fn send(&self, alert: &PushAlert, now: Timestamp) -> Delivery;
}
