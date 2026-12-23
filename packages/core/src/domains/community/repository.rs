use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::community::entities::{
    ContactSettings, Conversation, Message, NeighborRecord, Post, SettingsChange, Tie,
};
use crate::domains::notification::Notification;
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

#[async_trait]
pub trait CommunityRepository: Send + Sync {
    /// The defaults for somebody who never changed them.
    async fn settings(&self, user_id: Uuid) -> DomainResult<ContactSettings>;

    /// Applies the settings that are set; an empty phone number removes it.
    async fn update_settings(
        &self,
        user_id: Uuid,
        change: &SettingsChange,
    ) -> DomainResult<ContactSettings>;

    /// Everybody who lives in a household in use, except the viewer.
    async fn neighbors(&self, viewer: Uuid) -> DomainResult<Vec<NeighborRecord>>;

    async fn neighbor(&self, viewer: Uuid, user_id: Uuid) -> DomainResult<Option<NeighborRecord>>;

    /// Blocking somebody also stops following them, in both directions.
    async fn tie(&self, user_id: Uuid, other: Uuid, tie: Tie, now: Timestamp) -> DomainResult<()>;

    async fn untie(&self, user_id: Uuid, other: Uuid, tie: Tie) -> DomainResult<()>;

    /// How many messages `sender_id` sent since `since`.
    async fn sent_since(&self, sender_id: Uuid, since: Timestamp) -> DomainResult<u32>;

    /// Tells both people's open clients. `false` when there is a message with this id already.
    async fn insert_message(&self, message: &Message) -> DomainResult<bool>;

    /// The last message with each person, latest first, without names.
    async fn conversations(
        &self,
        user_id: Uuid,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Conversation>>;

    /// Newest first.
    async fn messages(
        &self,
        user_id: Uuid,
        other: Uuid,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Message>>;

    /// Marks what `other` wrote to `user_id` as read.
    async fn read_messages(&self, user_id: Uuid, other: Uuid, now: Timestamp) -> DomainResult<()>;

    /// Residents who are told about administrators' posts.
    async fn announcement_readers(&self) -> DomainResult<Vec<Uuid>>;

    /// Residents who follow `user_id`.
    async fn followers(&self, user_id: Uuid) -> DomainResult<Vec<Uuid>>;

    async fn insert_post(&self, post: &Post, notifications: &[Notification]) -> DomainResult<()>;

    /// Newest first, without neighbors' posts across a block. `query` is part of the title or the
    /// text, in lowercase.
    async fn posts(
        &self,
        viewer: Uuid,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Post>>;

    async fn post(&self, id: Uuid) -> DomainResult<Option<Post>>;

    /// Also deletes the notifications about it.
    async fn delete_post(&self, id: Uuid) -> DomainResult<()>;
}
