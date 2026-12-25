//! End-to-end encryption of messages in the browser (`docs/adr/008-encrypted-messages.md`), as
//! WebAssembly. Keys and formats come from RSAuth. Nothing here talks to a server: the web app does.
//!
//! Vaults, groups and requests cross as the JSON text of the API. A failure is thrown as an `Error`
//! whose `name` is a code and whose message is for people.

mod error;
mod people;

use rsauth::vault::{
    Change, Envelope, Familiarity, Header, Keys, OsRandom, RecoveryKey, Secret, Slot, SlotKind,
    encoding, new_id, unlock,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

pub use crate::error::Failure;
pub use crate::people::People;

type Outcome<T> = Result<T, JsValue>;

fn read<T: DeserializeOwned>(json: &str) -> Result<T, Failure> {
    Ok(serde_json::from_str(json)?)
}

fn write<T: Serialize>(value: &T) -> Result<String, Failure> {
    Ok(serde_json::to_string(value)?)
}

/// A recovery key for a new vault, or to replace the one of a vault. Show it once.
#[wasm_bindgen(js_name = newRecoveryKey)]
pub fn new_recovery_key() -> String {
    RecoveryKey::generate(&mut OsRandom).format()
}

/// The unlocked key of an account.
#[wasm_bindgen]
pub struct Vault {
    keys: Keys,
}

#[wasm_bindgen]
impl Vault {
    /// A new key for an account that is not encrypted yet.
    pub fn generate() -> Self {
        Self {
            keys: Keys::generate(&mut OsRandom),
        }
    }

    /// `kind` says what `secret` is: `password` with the OPAQUE export key of a sign-in, or
    /// `recovery_key`. `seen` is the highest epoch this device knows of.
    pub fn unlock(header: &str, kind: &str, secret: &str, seen: i32) -> Outcome<Vault> {
        let header: Header = read(header)?;
        Ok(Self {
            keys: open(&header, kind, secret, seen.into())?,
        })
    }

    /// The key as this browser kept it.
    pub fn import(text: &str) -> Outcome<Vault> {
        let keys = Keys::import(text).map_err(Failure::from)?;
        Ok(Self { keys })
    }

    pub fn export(&self) -> String {
        self.keys.export().to_string()
    }

    #[wasm_bindgen(getter)]
    pub fn kid(&self) -> String {
        self.keys.kid().to_string()
    }

    /// The body of `POST /auth/vault`. The sign-in password and the recovery key unlock it.
    pub fn create(&self, export_key: &str, recovery_key: &str, epoch: i32) -> Outcome<String> {
        let slots = vec![
            self.password_slot(new_id(&mut OsRandom), export_key)?,
            self.recovery_slot(recovery_key)?,
        ];
        let vault = self
            .keys
            .create(slots, epoch.into())
            .map_err(Failure::from)?;
        Ok(write(&vault)?)
    }

    /// The body of `PATCH /auth/vault` that lets the current password unlock the vault, instead of
    /// an earlier one.
    #[wasm_bindgen(js_name = setPassword)]
    pub fn set_password(&self, header: &str, export_key: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let changes = self.keys.change(&header, None);
        let changes = match header.password() {
            Some(slot) => changes.replace(self.password_slot(slot.id.clone(), export_key)?),
            None => changes.insert(self.password_slot(new_id(&mut OsRandom), export_key)?),
        };
        finish(changes.finish())
    }

    /// The body of `PATCH /auth/vault` that replaces every recovery key with this one.
    #[wasm_bindgen(js_name = setRecoveryKey)]
    pub fn set_recovery_key(&self, header: &str, recovery_key: &str) -> Outcome<String> {
        let header: Header = read(header)?;
        let mut changes = self
            .keys
            .change(&header, None)
            .insert(self.recovery_slot(recovery_key)?);
        for slot in &header.slots {
            if slot.kind == SlotKind::RecoveryKey {
                changes = changes.remove(slot.id.clone());
            }
        }
        finish(changes.finish())
    }
}

impl Vault {
    pub fn keys(&self) -> &Keys {
        &self.keys
    }

    fn password_slot(&self, id: String, export_key: &str) -> Result<Slot, Failure> {
        let export_key = encoding::decode(export_key, "exportKey")?;
        let slot = self
            .keys
            .password(&mut OsRandom, &id, "Password", &export_key)?;
        Ok(slot)
    }

    fn recovery_slot(&self, recovery_key: &str) -> Result<Slot, Failure> {
        let recovery_key = RecoveryKey::parse(recovery_key)?;
        let id = new_id(&mut OsRandom);
        Ok(self
            .keys
            .recovery(&mut OsRandom, &id, "Recovery Key", &recovery_key)?)
    }
}

fn finish(changed: Result<(Change, Header), rsauth::vault::VaultError>) -> Outcome<String> {
    let (change, _) = changed.map_err(Failure::from)?;
    Ok(write(&change)?)
}

/// Opens the vault with whichever way of this kind fits.
fn open(header: &Header, kind: &str, secret: &str, seen: i64) -> Result<Keys, Failure> {
    match kind {
        "password" => {
            let export_key = encoding::decode(secret, "exportKey")?;
            let secret = Secret::Password(&export_key);
            try_ways(header, SlotKind::Password, &secret, seen)
        }
        "recovery_key" => {
            let recovery_key = RecoveryKey::parse(secret)?;
            let secret = Secret::RecoveryKey(&recovery_key);
            try_ways(header, SlotKind::RecoveryKey, &secret, seen)
        }
        _ => Err(Failure::MissingWay),
    }
}

fn try_ways(
    header: &Header,
    kind: SlotKind,
    secret: &Secret<'_>,
    seen: i64,
) -> Result<Keys, Failure> {
    let mut failure = Failure::MissingWay;
    for slot in header.slots.iter().filter(|slot| slot.kind == kind) {
        match unlock(header, &slot.id, secret, Some(seen)) {
            Ok(keys) => return Ok(keys),
            Err(error) => failure = error.into(),
        }
    }
    Err(failure)
}

/// A new conversation key: the group's id and the body of `POST /auth/sharing/groups`.
#[wasm_bindgen(getter_with_clone)]
pub struct NewGroup {
    pub id: String,
    pub body: String,
}

/// What the account shares with its neighbors: its sharing key, the keys it accepted, and the keys
/// of its conversations. Neighbors' keys are the JSON of `GET /auth/sharing/people/{id}`.
#[wasm_bindgen]
pub struct Contacts {
    people: People,
}

#[wasm_bindgen]
impl Contacts {
    /// For an account without a sharing key.
    pub fn start(account: &str) -> Outcome<Contacts> {
        Ok(Self {
            people: People::start(account)?,
        })
    }

    pub fn open(vault: &Vault, account: &str, stored: &str, seen: i32) -> Outcome<Contacts> {
        Ok(Self {
            people: People::open(&vault.keys, account, stored, seen.into())?,
        })
    }

    #[wasm_bindgen(getter)]
    pub fn unsaved(&self) -> bool {
        self.people.unsaved()
    }

    /// The body of `PUT /auth/sharing`. Call `saved` with the revision the server answers.
    pub fn save(&self, vault: &Vault) -> Outcome<String> {
        Ok(self.people.save(&vault.keys)?)
    }

    pub fn saved(&mut self, revision: i32) {
        self.people.saved(revision.into());
    }

    #[wasm_bindgen(js_name = ownCode)]
    pub fn own_code(&self) -> Outcome<String> {
        Ok(self.people.own_code()?)
    }

    pub fn code(&self, account: &str, key: &str) -> Outcome<String> {
        Ok(self.people.code(account, key)?)
    }

    /// `new`, `accepted`, `verified` or `changed`.
    pub fn familiarity(&self, account: &str, key: &str) -> Outcome<String> {
        let name = match self.people.familiarity(account, key)? {
            Familiarity::New => "new",
            Familiarity::Accepted => "accepted",
            Familiarity::Verified => "verified",
            Familiarity::Changed => "changed",
        };
        Ok(name.to_owned())
    }

    /// `verified` when the person compared the codes.
    pub fn accept(&mut self, account: &str, key: &str, verified: bool) -> Outcome<()> {
        Ok(self.people.accept(account, key, verified)?)
    }

    #[wasm_bindgen(js_name = createGroup)]
    pub fn create_group(&mut self, vault: &Vault, account: &str, key: &str) -> Outcome<NewGroup> {
        let (id, body) = self.people.create_group(&vault.keys, account, key)?;
        Ok(NewGroup { id, body })
    }

    /// The `from` of `GET /auth/sharing/groups/{id}`, if this account opened the group before.
    pub fn epoch(&self, group: &str) -> Option<i32> {
        self.people
            .epoch(group)
            .and_then(|epoch| epoch.try_into().ok())
    }

    #[wasm_bindgen(js_name = openGroup)]
    pub fn open_group(&mut self, group: &str, state: &str) -> Outcome<()> {
        Ok(self.people.open_group(group, state)?)
    }

    #[wasm_bindgen(js_name = isOpen)]
    pub fn is_open(&self, group: &str) -> bool {
        self.people.is_open(group)
    }

    /// Whether new messages to this neighbor may use the group.
    pub fn fits(&self, group: &str, account: &str, key: &str) -> Outcome<bool> {
        Ok(self.people.fits(group, account, key)?)
    }

    /// `{ kid, sealed }` as JSON.
    pub fn seal(&self, group: &str, id: &str, recipient: &str, text: &str) -> Outcome<String> {
        Ok(write(&self.people.seal(group, id, recipient, text)?)?)
    }

    pub fn unseal(
        &self,
        group: &str,
        id: &str,
        sender: &str,
        recipient: &str,
        kid: String,
        sealed: String,
    ) -> Outcome<String> {
        let envelope = Envelope { kid, sealed };
        Ok(self
            .people
            .unseal(group, id, sender, recipient, &envelope)?)
    }
}
