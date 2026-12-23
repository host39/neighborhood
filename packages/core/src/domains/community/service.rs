use std::collections::HashMap;
use std::sync::Arc;

use jiff::ToSpan;
use uuid::Uuid;

use crate::domains::community::entities::{
    ContactSettings, Conversation, Message, Neighbor, Post, PostView, SealedMessage,
    SettingsChange, Tie,
};
use crate::domains::community::repository::CommunityRepository;
use crate::domains::household::Residency;
use crate::domains::notification::{NotificationKind, notify};
use crate::ports::accounts::Accounts;
use crate::ports::clock::Clock;
use crate::ports::keys::KeyGroups;
use crate::shared::actor::{Actor, Role};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

const MESSAGES_PER_MINUTE: u32 = 20;

pub struct CommunityService {
    community: Arc<dyn CommunityRepository>,
    residency: Residency,
    accounts: Arc<dyn Accounts>,
    keys: Arc<dyn KeyGroups>,
    clock: Arc<dyn Clock>,
}

impl CommunityService {
    pub fn new(
        community: Arc<dyn CommunityRepository>,
        residency: Residency,
        accounts: Arc<dyn Accounts>,
        keys: Arc<dyn KeyGroups>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            community,
            residency,
            accounts,
            keys,
            clock,
        }
    }

    pub async fn settings(&self, actor: &Actor) -> DomainResult<ContactSettings> {
        self.community.settings(actor.user_id).await
    }

    pub async fn update_settings(
        &self,
        actor: &Actor,
        change: SettingsChange,
    ) -> DomainResult<ContactSettings> {
        let change = change.validate()?;
        self.community.update_settings(actor.user_id, &change).await
    }

    /// Neighbors by name. `query` matches a part of the name or of a household's label.
    pub async fn neighbors(
        &self,
        actor: &Actor,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Neighbor>> {
        self.residency.require_community(actor).await?;
        let records = self.community.neighbors(actor.user_id).await?;
        let mut names = self
            .names(records.iter().map(|record| record.user_id))
            .await?;
        // Names are sealed in the database, so they are searched and sorted here.
        let query = query.unwrap_or_default().trim().to_lowercase();
        let mut found: Vec<(String, Neighbor)> = records
            .into_iter()
            .filter_map(|record| {
                let name = names.remove(&record.user_id)?;
                let key = name.to_lowercase();
                let matches = key.contains(&query)
                    || record
                        .households
                        .iter()
                        .any(|label| label.to_lowercase().contains(&query));
                matches.then(|| (key, record.shown_as(name)))
            })
            .collect();
        found.sort_by(|left, right| (&left.0, left.1.user_id).cmp(&(&right.0, right.1.user_id)));
        let total = found.len() as u64;
        let items = found
            .into_iter()
            .skip(page.offset as usize)
            .take(page.limit as usize)
            .map(|(_, neighbor)| neighbor)
            .collect();
        Ok(PaginatedResult { items, total })
    }

    pub async fn tie(&self, actor: &Actor, user_id: Uuid, tie: Tie) -> DomainResult<()> {
        self.residency.require_resident(actor).await?;
        let missing = || DomainError::not_found("Neighbor", user_id.to_string());
        let neighbor = self
            .community
            .neighbor(actor.user_id, user_id)
            .await?
            .ok_or_else(missing)?;
        if tie == Tie::Follow && (neighbor.blocked || neighbor.blocks_viewer) {
            return Err(DomainError::business_rule(
                "You cannot follow this neighbor.",
                "NEIGHBOR_BLOCKED",
            ));
        }
        self.community
            .tie(actor.user_id, user_id, tie, self.clock.now())
            .await
    }

    /// Works for people who moved out too, so an old block can always be lifted.
    pub async fn untie(&self, actor: &Actor, user_id: Uuid, tie: Tie) -> DomainResult<()> {
        self.community.untie(actor.user_id, user_id, tie).await
    }

    pub async fn conversations(
        &self,
        actor: &Actor,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Conversation>> {
        self.residency.require_resident(actor).await?;
        let mut found = self.community.conversations(actor.user_id, page).await?;
        let mut names = self
            .names(found.items.iter().map(|conversation| conversation.user_id))
            .await?;
        for conversation in &mut found.items {
            conversation.name = names.remove(&conversation.user_id);
        }
        Ok(found)
    }

    pub async fn messages(
        &self,
        actor: &Actor,
        user_id: Uuid,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Message>> {
        self.residency.require_resident(actor).await?;
        self.community.messages(actor.user_id, user_id, page).await
    }

    /// Refused, and not kept, when either side blocked the other or turned messages off, and
    /// when it is not sealed under the current key of a group they are both in.
    pub async fn send(
        &self,
        actor: &Actor,
        user_id: Uuid,
        content: SealedMessage,
    ) -> DomainResult<Message> {
        self.residency.require_resident(actor).await?;
        let now = self.clock.now();
        let message = Message {
            sender_id: actor.user_id,
            recipient_id: user_id,
            content: content.validate()?,
            created_at: now,
            read_at: None,
        };
        let missing = || DomainError::not_found("Neighbor", user_id.to_string());
        let neighbor = self
            .community
            .neighbor(actor.user_id, user_id)
            .await?
            .ok_or_else(missing)?;
        let accounts = self.accounts.active(&[user_id]).await?;
        if !accounts.iter().any(|account| account.role != Role::Gate) {
            return Err(missing());
        }
        if neighbor.blocked {
            return Err(DomainError::business_rule(
                "You blocked this neighbor. Unblock them to write.",
                "NEIGHBOR_BLOCKED",
            ));
        }
        if !self.community.settings(actor.user_id).await?.messages {
            return Err(DomainError::business_rule(
                "Turn on messages in your settings to write to neighbors.",
                "MESSAGES_OFF",
            ));
        }
        if !neighbor.accepts_messages() {
            return Err(DomainError::business_rule(
                "This neighbor does not take messages from you.",
                "MESSAGES_REFUSED",
            ));
        }
        let people = [actor.user_id, user_id];
        let key = self.keys.key(message.content.group_id, people).await?;
        if key.as_ref() != Some(&message.content.kid) {
            return Err(DomainError::business_rule(
                "The encryption key of this conversation changed. Open it again and resend.",
                "MESSAGE_KEY_REPLACED",
            ));
        }
        let sent = self
            .community
            .sent_since(actor.user_id, now - 1.minute())
            .await?;
        if sent >= MESSAGES_PER_MINUTE {
            return Err(DomainError::business_rule(
                "You are sending messages too fast. Wait a minute.",
                "MESSAGES_TOO_FAST",
            ));
        }
        if !self.community.insert_message(&message).await? {
            return Err(DomainError::business_rule(
                "This message was sent already.",
                "MESSAGE_SENT",
            ));
        }
        Ok(message)
    }

    pub async fn read_messages(&self, actor: &Actor, user_id: Uuid) -> DomainResult<()> {
        self.community
            .read_messages(actor.user_id, user_id, self.clock.now())
            .await
    }

    pub async fn posts(
        &self,
        actor: &Actor,
        query: Option<&str>,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<PostView>> {
        self.residency.require_community(actor).await?;
        let found = self.community.posts(actor.user_id, query, page).await?;
        let names = self
            .names(found.items.iter().filter_map(|post| post.author_id))
            .await?;
        Ok(PaginatedResult {
            items: found
                .items
                .into_iter()
                .map(|post| PostView {
                    author_name: post.author_id.and_then(|id| names.get(&id).cloned()),
                    post,
                })
                .collect(),
            total: found.total,
        })
    }

    /// A post of the committee is an announcement unless they say otherwise. Everybody who did
    /// not turn announcements off is told; about a neighbor's post, only those who follow them.
    pub async fn publish(
        &self,
        actor: &Actor,
        title: &str,
        body: &str,
        announcement: Option<bool>,
    ) -> DomainResult<PostView> {
        self.residency.require_community(actor).await?;
        let announcement = announcement.unwrap_or(actor.on_committee());
        if announcement {
            actor.require_committee()?;
        }
        let now = self.clock.now();
        let post = Post::new(actor.user_id, announcement, title, body, now)?;
        let (readers, kind) = if announcement {
            let readers = self.community.announcement_readers().await?;
            (readers, NotificationKind::Announcement)
        } else {
            let readers = self.community.followers(actor.user_id).await?;
            (readers, NotificationKind::Post)
        };
        let readers = readers.into_iter().filter(|id| *id != actor.user_id);
        let notifications = notify(readers, kind, post.id, now);
        self.community.insert_post(&post, &notifications).await?;
        let author_name = self.names([actor.user_id]).await?.remove(&actor.user_id);
        Ok(PostView { post, author_name })
    }

    /// The author, or somebody on the committee who moderates.
    pub async fn delete_post(&self, actor: &Actor, id: Uuid) -> DomainResult<()> {
        self.residency.require_community(actor).await?;
        let post = self
            .community
            .post(id)
            .await?
            .ok_or_else(|| DomainError::not_found("Post", id.to_string()))?;
        if post.author_id != Some(actor.user_id) {
            actor.require_committee()?;
        }
        self.community.delete_post(id).await
    }

    async fn names(
        &self,
        ids: impl IntoIterator<Item = Uuid>,
    ) -> DomainResult<HashMap<Uuid, String>> {
        let ids: Vec<Uuid> = ids.into_iter().collect();
        let accounts = self.accounts.active(&ids).await?;
        Ok(accounts
            .into_iter()
            .map(|account| (account.id, account.name))
            .collect())
    }
}
