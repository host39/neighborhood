//! What the committee sets for the gate: the gates themselves, the rules and the watch list.

use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::gate::entities::visitor_name;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::text;

const GATE_NAME_MAX: usize = 40;
const REASON_MAX: usize = 200;
const CALL_AFTER_MAX: u8 = 10;
/// The digits of a phone number that count. Country codes and leading zeros come before them.
const PHONE_DIGITS: usize = 10;

/// A way into the community.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gate {
    pub id: Uuid,
    /// Unique whatever its case.
    pub name: String,
    pub created_at: Timestamp,
    /// Set means nobody works there any more. Its visitors stay in the log.
    pub closed_at: Option<Timestamp>,
}

impl Gate {
    pub fn new(name: &str, now: Timestamp) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            name: valid_name(name)?,
            created_at: now,
            closed_at: None,
        })
    }
}

/// `None` leaves a field as it is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GateChange {
    pub name: Option<String>,
    pub closed: Option<bool>,
}

impl GateChange {
    pub fn validate(self) -> DomainResult<Self> {
        Ok(Self {
            name: self.name.as_deref().map(valid_name).transpose()?,
            closed: self.closed,
        })
    }
}

fn valid_name(name: &str) -> DomainResult<String> {
    text::line("name", name, GATE_NAME_MAX)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GateRules {
    /// Minutes without an answer before the gate rings again.
    pub call_after: u8,
    /// Owners who live elsewhere are asked about visitors too.
    pub ask_absent_owners: bool,
    /// Residents can have a delivery left at the gate.
    pub leave_at_gate: bool,
}

impl Default for GateRules {
    fn default() -> Self {
        Self {
            call_after: 2,
            ask_absent_owners: true,
            leave_at_gate: true,
        }
    }
}

impl GateRules {
    pub fn validate(self) -> DomainResult<Self> {
        if (1..=CALL_AFTER_MAX).contains(&self.call_after) {
            Ok(self)
        } else {
            Err(
                DomainError::validation(format!("Choose from 1 to {CALL_AFTER_MAX} minutes."))
                    .with_field("callAfter"),
            )
        }
    }
}

/// Somebody the gate should be careful with. It warns and refuses nobody.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatchEntry {
    pub id: Uuid,
    pub name: String,
    pub phone: Option<String>,
    pub reason: String,
    /// `None` once the account is deleted.
    pub added_by: Option<Uuid>,
    pub created_at: Timestamp,
}

impl WatchEntry {
    pub fn new(
        name: &str,
        phone: Option<&str>,
        reason: &str,
        added_by: Uuid,
        now: Timestamp,
    ) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            name: visitor_name(name).map_err(|error| error.with_field("name"))?,
            phone: text::optional_phone(phone)?,
            reason: text::line("reason", reason, REASON_MAX)?,
            added_by: Some(added_by),
            created_at: now,
        })
    }

    fn matches(&self, name: &str, phone: Option<&str>) -> bool {
        let digits = |phone: &str| {
            let digits: Vec<u8> = phone.bytes().filter(u8::is_ascii_digit).collect();
            digits[digits.len().saturating_sub(PHONE_DIGITS)..].to_vec()
        };
        spoken(&self.name) == spoken(name)
            || self
                .phone
                .as_deref()
                .zip(phone)
                .is_some_and(|(watched, given)| digits(watched) == digits(given))
    }
}

/// A name whatever its case and spaces.
fn spoken(name: &str) -> Vec<String> {
    name.split_whitespace().map(str::to_lowercase).collect()
}

/// The reason of the first entry with this name or phone number.
pub fn warning(watched: &[WatchEntry], name: &str, phone: Option<&str>) -> Option<String> {
    watched
        .iter()
        .find(|entry| entry.matches(name, phone))
        .map(|entry| entry.reason.clone())
}

/// The gate today.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GateSummary {
    /// Visits since yesterday of people who did not leave yet.
    pub inside: u64,
    pub waiting: u64,
    pub denied: u64,
    /// Visitors with a pass for today who did not come yet.
    pub expected: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_or_a_phone_number_is_enough_to_warn() {
        let added = Uuid::now_v7();
        let entry = |name, phone| {
            WatchEntry::new(name, phone, "Sold fakes", added, Timestamp::UNIX_EPOCH).expect("valid")
        };
        let list = [
            entry("Ramesh  Kumar", Some("+91 98765 43210")),
            entry("Someone", None),
        ];
        let warned = |name, phone| warning(&list, name, phone).is_some();
        assert!(warned("ramesh kumar", None));
        assert!(warned("Another", Some("098765-43210")));
        assert!(!warned("Another", Some("98765 43211")));
        assert!(!warned("Ramesh", None));
    }

    #[test]
    fn rules_keep_the_wait_short() {
        let rules = GateRules::default();
        assert_eq!(rules.validate().expect("valid"), rules);
        for call_after in [0, 11] {
            assert!(
                GateRules {
                    call_after,
                    ..rules
                }
                .validate()
                .is_err()
            );
        }
    }
}
