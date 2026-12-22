//! The account's sharing key, the neighbors' keys it accepted, and the keys of its conversations.

use std::collections::HashMap;

use rsauth::vault::{
    Envelope, Familiarity, Group, GroupState, Identity, Keys, OsRandom, PublicKey, Seat, Sharing,
    Trust, new_id,
};
use serde::{Deserialize, Serialize};

use crate::error::Failure;
use crate::{read, write};

const LABEL: &str = "neighborhood/message/v1";

/// What is sealed. JSON, so that a later version can hold more than text.
#[derive(Deserialize, Serialize)]
struct Content {
    text: String,
}

/// Binds a message to its two people and its direction, so the server cannot turn it around.
fn direction(sender: &str, recipient: &str) -> String {
    format!("{sender}/{recipient}")
}

/// A secret, like [`Keys`].
pub struct People {
    identity: Identity,
    trust: Trust,
    /// What the server has.
    saved: Trust,
    revision: i64,
    groups: HashMap<String, Group>,
}

impl People {
    /// A new sharing key for `account`, which the server does not have yet.
    pub fn start(account: &str) -> Result<Self, Failure> {
        Ok(Self {
            identity: Identity::generate(&mut OsRandom, account)?,
            trust: Trust::new(),
            saved: Trust::new(),
            revision: 0,
            groups: HashMap::new(),
        })
    }

    /// `stored` is the answer of `GET /auth/sharing`, and `seen` the highest revision this device
    /// knows of.
    pub fn open(keys: &Keys, account: &str, stored: &str, seen: i64) -> Result<Self, Failure> {
        let stored: Sharing = read(stored)?;
        let (identity, trust) = stored.open(keys, account, seen)?;
        Ok(Self {
            identity,
            saved: trust.clone(),
            trust,
            revision: stored.revision,
            groups: HashMap::new(),
        })
    }

    pub fn revision(&self) -> i64 {
        self.revision
    }

    /// Whether the server does not have everything yet.
    pub fn unsaved(&self) -> bool {
        self.revision == 0 || self.trust != self.saved
    }

    /// The body of `PUT /auth/sharing`. Call [`People::saved`] once the server took it.
    pub fn save(&self, keys: &Keys) -> Result<String, Failure> {
        write(
            &self
                .identity
                .save(&mut OsRandom, keys, &self.trust, self.revision)?,
        )
    }

    pub fn saved(&mut self, revision: i64) {
        self.revision = revision;
        self.saved = self.trust.clone();
    }

    /// The account's own code, which neighbors compare with what they see.
    pub fn own_code(&self) -> Result<String, Failure> {
        Ok(self.identity.public().code(self.identity.account())?)
    }

    pub fn code(&self, account: &str, key: &str) -> Result<String, Failure> {
        Ok(read::<PublicKey>(key)?.code(account)?)
    }

    pub fn familiarity(&self, account: &str, key: &str) -> Result<Familiarity, Failure> {
        Ok(self.trust.familiarity(account, &read(key)?)?)
    }

    pub fn accept(&mut self, account: &str, key: &str, verified: bool) -> Result<(), Failure> {
        Ok(self.trust.accept(account, &read(key)?, verified)?)
    }

    /// A key for the conversation with `account`, whose key was accepted: the group's id and the
    /// body of `POST /auth/sharing/groups`. Both people manage it, so either can leave.
    pub fn create_group(&mut self, account: &str, key: &str) -> Result<(String, String), Failure> {
        let id = new_id(&mut OsRandom);
        let seats = [
            Seat {
                account: self.identity.account().to_owned(),
                key: self.identity.public(),
                manager: true,
            },
            Seat {
                account: account.to_owned(),
                key: read(key)?,
                manager: true,
            },
        ];
        let (group, change) =
            self.identity
                .create_group(&mut OsRandom, &mut self.trust, &id, &seats)?;
        self.groups.insert(id.clone(), group);
        Ok((id, write(&change)?))
    }

    /// The epoch from which to ask the server for a group.
    pub fn epoch(&self, group: &str) -> Option<i64> {
        self.trust.epoch(group)
    }

    /// `state` is the answer of `GET /auth/sharing/groups/{id}`.
    pub fn open_group(&mut self, group: &str, state: &str) -> Result<(), Failure> {
        let state: GroupState = read(state)?;
        let opened = self.identity.open_group(&mut self.trust, group, &state)?;
        self.groups.insert(group.to_owned(), opened);
        Ok(())
    }

    pub fn is_open(&self, group: &str) -> bool {
        self.groups.contains_key(group)
    }

    /// Whether new messages to `account` may use this group: nobody else is in it, both are still
    /// in it, and it was made for the keys both have now.
    pub fn fits(&self, group: &str, account: &str, key: &str) -> Result<bool, Failure> {
        let Some(group) = self.groups.get(group) else {
            return Ok(false);
        };
        let key: PublicKey = read(key)?;
        let accepted = matches!(
            self.trust.familiarity(account, &key)?,
            Familiarity::Accepted | Familiarity::Verified
        );
        let own = self.identity.account();
        let people = [
            (own, self.identity.public().fingerprint(own)?),
            (account, key.fingerprint(account)?),
        ];
        let members = &group.header().members;
        Ok(accepted
            && members.len() == people.len()
            && people.iter().all(|(account, fingerprint)| {
                group.members().iter().any(|member| member == account)
                    && members.iter().any(|member| {
                        member.account == *account && member.fingerprint == *fingerprint
                    })
            }))
    }

    pub fn seal(
        &self,
        group: &str,
        id: &str,
        recipient: &str,
        text: &str,
    ) -> Result<Envelope, Failure> {
        let group = self.groups.get(group).ok_or(Failure::ClosedGroup)?;
        let kind = direction(self.identity.account(), recipient);
        let content = Content {
            text: text.to_owned(),
        };
        Ok(group
            .keys()
            .seal_value(&mut OsRandom, LABEL, &kind, id, &content)?)
    }

    /// The text of a message, which must be the one that `sender` wrote to `recipient`.
    pub fn unseal(
        &self,
        group: &str,
        id: &str,
        sender: &str,
        recipient: &str,
        envelope: &Envelope,
    ) -> Result<String, Failure> {
        let group = self.groups.get(group).ok_or(Failure::ClosedGroup)?;
        let kind = direction(sender, recipient);
        let content: Content = group
            .key(&envelope.kid)?
            .open_value(LABEL, &kind, id, envelope)?;
        Ok(content.text)
    }
}
