use jiff::{Timestamp, ToSpan};
use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::text;

const NAME_MAX: usize = 80;
const DESCRIPTION_MAX: usize = 2_000;
const CAPACITY_MAX: u32 = 1_000;
const SLOT_HOURS_MAX: i64 = 24;
const AHEAD_HOURS_MAX: i64 = 366 * 24;
const SLOTS_MAX: usize = 100;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Amenity {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    /// Set means the amenity is hidden from residents and takes no reservations.
    pub archived_at: Option<Timestamp>,
}

impl Amenity {
    pub fn new(name: &str, description: Option<&str>, now: Timestamp) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            name: valid_name(name)?,
            description: valid_description(description)?,
            created_at: now,
            archived_at: None,
        })
    }
}

/// An administrator's edit. `None` leaves a field as it is; a blank description removes it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AmenityChange {
    pub name: Option<String>,
    pub description: Option<String>,
    pub archived: Option<bool>,
}

impl AmenityChange {
    pub fn validate(self) -> DomainResult<Self> {
        Ok(Self {
            name: self.name.as_deref().map(valid_name).transpose()?,
            description: self
                .description
                .as_deref()
                .map(|text| valid_description(Some(text)).map(Option::unwrap_or_default))
                .transpose()?,
            archived: self.archived,
        })
    }
}

fn valid_name(name: &str) -> DomainResult<String> {
    text::line("name", name, NAME_MAX)
}

fn valid_description(description: Option<&str>) -> DomainResult<Option<String>> {
    text::optional_paragraph("description", description, DESCRIPTION_MAX)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NewSlot {
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    /// How many households can reserve it.
    pub capacity: u32,
}

/// A time an amenity can be reserved for. Slots of one amenity never overlap.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Slot {
    pub id: Uuid,
    pub amenity_id: Uuid,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub capacity: u32,
}

impl Slot {
    /// Checks a batch and orders it by time.
    pub fn publish(
        amenity_id: Uuid,
        mut slots: Vec<NewSlot>,
        now: Timestamp,
    ) -> DomainResult<Vec<Self>> {
        if slots.is_empty() || slots.len() > SLOTS_MAX {
            return Err(refused(format!(
                "Publish 1 to {SLOTS_MAX} slots at a time."
            )));
        }
        slots.sort_by_key(|slot| slot.starts_at);
        for slot in &slots {
            if slot.ends_at <= slot.starts_at {
                return Err(refused("A slot must end after it starts."));
            }
            if slot.ends_at > slot.starts_at + SLOT_HOURS_MAX.hours() {
                return Err(refused(format!(
                    "A slot lasts at most {SLOT_HOURS_MAX} hours."
                )));
            }
            if slot.starts_at <= now {
                return Err(refused("A slot must start in the future."));
            }
            if slot.starts_at > now + AHEAD_HOURS_MAX.hours() {
                return Err(refused("Publish slots at most a year ahead."));
            }
            if !(1..=CAPACITY_MAX).contains(&slot.capacity) {
                return Err(refused(format!(
                    "Enter a capacity from 1 to {CAPACITY_MAX}."
                )));
            }
        }
        if slots
            .windows(2)
            .any(|pair| pair[1].starts_at < pair[0].ends_at)
        {
            return Err(refused("These slots overlap each other."));
        }
        Ok(slots
            .into_iter()
            .map(|slot| Self {
                id: Uuid::now_v7(),
                amenity_id,
                starts_at: slot.starts_at,
                ends_at: slot.ends_at,
                capacity: slot.capacity,
            })
            .collect())
    }
}

fn refused(message: impl Into<String>) -> DomainError {
    DomainError::validation(message).with_field("slots")
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotDetails {
    pub slot: Slot,
    pub reserved: u32,
    /// The standing reservation of one of the caller's households.
    pub reservation_id: Option<Uuid>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reservation {
    pub id: Uuid,
    pub slot_id: Uuid,
    pub household_id: Uuid,
    pub created_at: Timestamp,
    pub cancelled_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReservationDetails {
    pub reservation: Reservation,
    pub amenity_id: Uuid,
    pub amenity_name: String,
    pub household_label: String,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReservationFilter {
    /// `None` is every household.
    pub households: Option<Vec<Uuid>>,
    /// Only reservations that stand and whose slot has not ended at this time.
    pub upcoming: Option<Timestamp>,
}

/// What happened to a request for a slot, decided while the slot is locked.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReserveOutcome {
    Reserved,
    /// Every place is taken.
    Full,
    /// The household has a reservation for this slot.
    Repeated,
    /// The slot was withdrawn, or its amenity archived.
    Gone,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(start: i64, hours: i64) -> NewSlot {
        let starts_at = Timestamp::UNIX_EPOCH + start.hours();
        NewSlot {
            starts_at,
            ends_at: starts_at + hours.hours(),
            capacity: 1,
        }
    }

    fn publish(slots: Vec<NewSlot>) -> DomainResult<Vec<Slot>> {
        Slot::publish(Uuid::now_v7(), slots, Timestamp::UNIX_EPOCH)
    }

    #[test]
    fn publishes_slots_in_order() {
        let slots = publish(vec![slot(3, 1), slot(1, 2)]).expect("adjacent slots are fine");
        assert!(slots[0].starts_at < slots[1].starts_at);
    }

    #[test]
    fn refuses_slots_that_make_no_sense() {
        let mut crowded = slot(1, 1);
        crowded.capacity = 0;
        for slots in [
            vec![],
            vec![slot(0, 1)],
            vec![slot(1, 0)],
            vec![slot(1, 25)],
            vec![slot(AHEAD_HOURS_MAX + 1, 1)],
            vec![slot(1, 2), slot(2, 2)],
            vec![crowded],
            vec![slot(1, 1); SLOTS_MAX + 1],
        ] {
            assert!(publish(slots.clone()).is_err(), "{slots:?}");
        }
    }

    #[test]
    fn a_blank_description_removes_it() {
        let change = AmenityChange {
            description: Some(" ".to_owned()),
            ..AmenityChange::default()
        };
        let change = change.validate().expect("valid");
        assert_eq!(change.description.as_deref(), Some(""));
    }
}
