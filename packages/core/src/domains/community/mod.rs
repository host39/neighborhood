//! Neighbors: who they are, who may contact them, what they post and what they hear about.

mod entities;
mod repository;
mod service;

pub use crate::domains::community::entities::{
    ContactSettings, Conversation, Message, Neighbor, NeighborRecord, Post, PostView,
    SealedMessage, SettingsChange, Tie,
};
pub use crate::domains::community::repository::CommunityRepository;
pub use crate::domains::community::service::CommunityService;
