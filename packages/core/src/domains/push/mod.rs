//! Alerts for people whose app is closed, through the push service their browser or phone chose
//! (Web Push, which UnifiedPush speaks too). Only a visitor at the gate is worth one.

mod entities;
mod repository;
mod sender;
mod service;

pub use crate::domains::push::entities::{PushAlert, PushSubscription};
pub use crate::domains::push::repository::PushRepository;
pub use crate::domains::push::sender::{Delivery, PushSender};
pub use crate::domains::push::service::PushService;
