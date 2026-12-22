use jiff::Timestamp;
use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::text;

const PHONE_MIN: usize = 5;
const PHONE_MAX: usize = 24;
const TITLE_MAX: usize = 120;
const POST_MAX: usize = 5_000;
const MESSAGE_MAX: usize = 2_000;

/// Who may contact a person and what they are told about. The defaults are those of an account
/// that never changed anything.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContactSettings {
    /// Neighbors can write to them.
    pub messages: bool,
    /// Neighbors see their phone number.
    pub calls: bool,
    /// They are told about administrators' posts.
    pub announcements: bool,
    /// Administrators are told about new and reopened tickets.
    pub tickets: bool,
    pub phone: Option<String>,
}

impl Default for ContactSettings {
    fn default() -> Self {
        Self {
            messages: true,
            calls: false,
            announcements: true,
            tickets: true,
            phone: None,
        }
    }
}

/// `None` leaves a setting as it is; a blank phone number removes it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SettingsChange {
    pub messages: Option<bool>,
    pub calls: Option<bool>,
    pub announcements: Option<bool>,
    pub tickets: Option<bool>,
    pub phone: Option<String>,
}

impl SettingsChange {
    pub fn validate(self) -> DomainResult<Self> {
        let phone = self
            .phone
            .map(|phone| match phone.trim() {
                "" => Ok(String::new()),
                phone => valid_phone(phone),
            })
            .transpose()?;
        Ok(Self { phone, ..self })
    }
}

fn valid_phone(phone: &str) -> DomainResult<String> {
    let digits = phone.bytes().filter(u8::is_ascii_digit).count();
    let shaped = phone.len() <= PHONE_MAX
        && digits >= PHONE_MIN
        && phone.bytes().enumerate().all(|(index, byte)| match byte {
            b'+' => index == 0,
            b'0'..=b'9' | b' ' | b'-' | b'(' | b')' => true,
            _ => false,
        });
    if shaped {
        Ok(phone.to_owned())
    } else {
        Err(
            DomainError::validation("Enter a phone number, for example +91 98765 43210.")
                .with_field("phone"),
        )
    }
}

/// What one person chose about another.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tie {
    /// Neither can write to the other or see their number or posts.
    Block,
    /// Be told about their posts.
    Follow,
}

/// A resident as the database knows them, seen by one neighbor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeighborRecord {
    pub user_id: Uuid,
    pub households: Vec<String>,
    pub settings: ContactSettings,
    /// The viewer blocked them.
    pub blocked: bool,
    /// They blocked the viewer.
    pub blocks_viewer: bool,
    pub followed: bool,
}

/// A resident as a neighbor sees them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Neighbor {
    pub user_id: Uuid,
    pub name: String,
    pub households: Vec<String>,
    pub accepts_messages: bool,
    /// Only when they turned calls on.
    pub phone: Option<String>,
    pub blocked: bool,
    pub followed: bool,
}

impl NeighborRecord {
    pub fn accepts_messages(&self) -> bool {
        self.settings.messages && !self.blocked && !self.blocks_viewer
    }

    pub fn shown_as(self, name: String) -> Neighbor {
        let reachable = !self.blocked && !self.blocks_viewer;
        Neighbor {
            accepts_messages: self.accepts_messages(),
            phone: self
                .settings
                .phone
                .filter(|_| self.settings.calls && reachable),
            user_id: self.user_id,
            name,
            households: self.households,
            blocked: self.blocked,
            followed: self.followed,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    pub id: Uuid,
    pub sender_id: Uuid,
    pub recipient_id: Uuid,
    pub body: String,
    pub created_at: Timestamp,
    pub read_at: Option<Timestamp>,
}

impl Message {
    pub fn new(
        sender_id: Uuid,
        recipient_id: Uuid,
        body: &str,
        now: Timestamp,
    ) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            sender_id,
            recipient_id,
            body: text::paragraph("body", body, MESSAGE_MAX)?,
            created_at: now,
            read_at: None,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Conversation {
    pub user_id: Uuid,
    /// `None` when the account is disabled.
    pub name: Option<String>,
    pub last: Message,
    pub unread: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Post {
    pub id: Uuid,
    /// `None` once the account is deleted.
    pub author_id: Option<Uuid>,
    /// From the administrators to everybody, rather than from a neighbor.
    pub announcement: bool,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
}

impl Post {
    pub fn new(
        author_id: Uuid,
        announcement: bool,
        title: &str,
        body: &str,
        now: Timestamp,
    ) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            author_id: Some(author_id),
            announcement,
            title: text::line("title", title, TITLE_MAX)?,
            body: text::paragraph("body", body, POST_MAX)?,
            created_at: now,
        })
    }
}

/// A post with its author's name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PostView {
    pub post: Post,
    pub author_name: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(settings: ContactSettings) -> NeighborRecord {
        NeighborRecord {
            user_id: Uuid::now_v7(),
            households: vec!["A-101".to_owned()],
            settings,
            blocked: false,
            blocks_viewer: false,
            followed: false,
        }
    }

    #[test]
    fn a_new_account_takes_messages_and_no_calls() {
        let settings = ContactSettings {
            phone: Some("+91 98765 43210".to_owned()),
            ..ContactSettings::default()
        };
        assert!(settings.announcements);
        let neighbor = record(settings).shown_as("Asha".to_owned());
        assert!(neighbor.accepts_messages);
        assert_eq!(neighbor.phone, None);
        assert!(!neighbor.followed);
    }

    #[test]
    fn blocking_works_both_ways() {
        let settings = ContactSettings {
            calls: true,
            phone: Some("98765".to_owned()),
            ..ContactSettings::default()
        };
        let open = record(settings.clone()).shown_as(String::new());
        assert_eq!(open.phone.as_deref(), Some("98765"));
        for (blocked, blocks_viewer) in [(true, false), (false, true)] {
            let neighbor = NeighborRecord {
                blocked,
                blocks_viewer,
                ..record(settings.clone())
            }
            .shown_as(String::new());
            assert!(!neighbor.accepts_messages);
            assert_eq!(neighbor.phone, None);
        }
    }

    #[test]
    fn checks_phone_numbers() {
        let change = |phone: &str| {
            SettingsChange {
                phone: Some(phone.to_owned()),
                ..SettingsChange::default()
            }
            .validate()
        };
        assert!(change("+1 (415) 555-0100").is_ok());
        assert_eq!(change(" ").expect("removed").phone.as_deref(), Some(""));
        for phone in ["call me", "123", "98+7654", "1234567890123456789012345"] {
            assert!(change(phone).is_err(), "{phone}");
        }
    }
}
