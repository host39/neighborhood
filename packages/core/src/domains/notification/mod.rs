//! What a person should notice when they open the app. Services decide who is told; the rows are
//! written in the same transaction as the event they announce.

mod entities;
mod news;
mod repository;
mod service;

pub use crate::domains::notification::entities::{Notification, NotificationKind, notify};
pub use crate::domains::notification::news::News;
pub use crate::domains::notification::repository::NotificationRepository;
pub use crate::domains::notification::service::NotificationService;
