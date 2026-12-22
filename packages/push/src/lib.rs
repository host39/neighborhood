//! Web Push ([RFC 8030](https://www.rfc-editor.org/rfc/rfc8030)), the adapter of core's
//! `PushSender`. Browsers bring their own push service, and UnifiedPush lets a phone use one the
//! community hosts itself.
//!
//! - `seal` encrypts a message for one device, so the push service cannot read it.
//! - `vapid` proves to the push service that this server sent it.
//! - `client` sends it. The address comes from a client, so `address` keeps the server from being
//!   pointed at its own network.

mod address;
mod client;
mod seal;
mod vapid;

pub use crate::client::{PushConfig, WebPush};
pub use crate::vapid::{Contact, VapidKey};
