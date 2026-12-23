//! Passes and the decision whether one lets somebody in.

use jiff::civil::{Time, Weekday};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use uuid::Uuid;

use crate::domains::gate::entities::{VisitorKind, visitor_name};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::labels::labels;
use crate::shared::text;

/// Crockford's base32: no I, L, O or U, so a code survives being read aloud.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_LENGTH: usize = 8;
const PEOPLE_MAX: u8 = 20;
const VEHICLE_MAX: usize = 20;
const SINGLE_HOURS_MAX: i64 = 30 * 24;
const WEEKLY_HOURS_MAX: i64 = 366 * 24;

/// Days and hours a recurring pass works, in the community's time zone. A window whose end is not
/// after its start runs past midnight and belongs to the day it starts on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeeklyWindow {
    pub days: Vec<Weekday>,
    pub from: Time,
    pub to: Time,
}

impl WeeklyWindow {
    pub fn new(mut days: Vec<Weekday>, from: Time, to: Time) -> DomainResult<Self> {
        days.sort_by_key(|day| day.to_monday_one_offset());
        days.dedup();
        if days.is_empty() {
            return Err(DomainError::validation("Choose at least one day.").with_field("days"));
        }
        if from == to {
            return Err(DomainError::validation(
                "The hours must end at another time than they start.",
            )
            .with_field("to"));
        }
        Ok(Self { days, from, to })
    }

    /// Whether today's hours are over. Hours past midnight end tomorrow.
    fn over(&self, now: Timestamp, zone: &TimeZone) -> bool {
        self.from < self.to && zone.to_datetime(now).time() >= self.to
    }

    fn contains(&self, at: Timestamp, zone: &TimeZone) -> bool {
        let local = zone.to_datetime(at);
        let (today, time) = (local.date().weekday(), local.time());
        if self.from < self.to {
            return self.days.contains(&today) && self.from <= time && time < self.to;
        }
        (self.days.contains(&today) && time >= self.from)
            || (self.days.contains(&today.previous()) && time < self.to)
    }
}

/// A resident's request for a pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewPass {
    pub household_id: Uuid,
    pub kind: VisitorKind,
    pub visitor_name: String,
    /// How many come, the visitor included.
    pub people: u8,
    /// The number plate, for a cab.
    pub vehicle: Option<String>,
    pub valid_from: Timestamp,
    pub valid_until: Timestamp,
    /// Set makes the pass recurring: it works again and again in these hours. Without it the pass
    /// lets one visit in.
    pub weekly: Option<WeeklyWindow>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pass {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    /// `None` once the account is deleted, which also ends the pass.
    pub created_by: Option<Uuid>,
    pub kind: VisitorKind,
    pub visitor_name: String,
    pub people: u8,
    pub vehicle: Option<String>,
    /// What the visitor shows or says at the gate.
    pub code: String,
    pub valid_from: Timestamp,
    pub valid_until: Timestamp,
    pub weekly: Option<WeeklyWindow>,
    pub created_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    /// When somebody first came in with it.
    pub used_at: Option<Timestamp>,
}

impl Pass {
    pub fn create(
        input: NewPass,
        household_label: &str,
        created_by: Uuid,
        now: Timestamp,
    ) -> DomainResult<Self> {
        let refused = |message: String| DomainError::validation(message).with_field("validUntil");
        if input.valid_until <= input.valid_from || input.valid_until <= now {
            return Err(refused(
                "A pass must end in the future, after it starts.".to_owned(),
            ));
        }
        let hours = if input.weekly.is_some() {
            WEEKLY_HOURS_MAX
        } else {
            SINGLE_HOURS_MAX
        };
        if input.valid_until > input.valid_from + hours.hours()
            || input.valid_from > now + WEEKLY_HOURS_MAX.hours()
        {
            return Err(refused(format!(
                "This pass can last at most {} days and must start within a year.",
                hours / 24
            )));
        }
        if !(1..=PEOPLE_MAX).contains(&input.people) {
            return Err(DomainError::validation(format!(
                "A pass is for 1 to {PEOPLE_MAX} people."
            ))
            .with_field("people"));
        }
        Ok(Self {
            id: Uuid::now_v7(),
            household_id: input.household_id,
            household_label: household_label.to_owned(),
            created_by: Some(created_by),
            kind: input.kind,
            visitor_name: visitor_name(&input.visitor_name)?,
            people: input.people,
            vehicle: text::optional_line("vehicle", input.vehicle.as_deref(), VEHICLE_MAX)?,
            code: new_code(),
            valid_from: input.valid_from,
            valid_until: input.valid_until,
            weekly: input.weekly,
            created_at: now,
            revoked_at: None,
            used_at: None,
        })
    }

    /// Why the pass does not let somebody in at `now`, or `None` when it does.
    pub fn refusal(
        &self,
        standing: PassStanding,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Option<Refusal> {
        if self.revoked_at.is_some() || !standing.vouched {
            Some(Refusal::Revoked)
        } else if now < self.valid_from {
            Some(Refusal::TooEarly)
        } else if now >= self.valid_until {
            Some(Refusal::Expired)
        } else {
            match &self.weekly {
                Some(window) if !window.contains(now, zone) => Some(Refusal::OutsideHours),
                None if self.used_at.is_some() => Some(Refusal::Used),
                _ => None,
            }
        }
    }
}

/// What the database knows about a pass beyond its own row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PassStanding {
    /// The household is in use and the person who made the pass still lives there. A pass ends
    /// with their stay, so it never lets anybody in to the next residents.
    pub vouched: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// No pass has this code.
    Unknown,
    Revoked,
    TooEarly,
    Expired,
    OutsideHours,
    Used,
}

labels!(Refusal {
    Unknown => "unknown",
    Revoked => "revoked",
    TooEarly => "too_early",
    Expired => "expired",
    OutsideHours => "outside_hours",
    Used => "used",
});

/// How gate staff name a pass: by the code the visitor shows, or by its line in the list of
/// expected visitors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PassKey<'a> {
    /// As it was typed.
    Code(&'a str),
    Id(Uuid),
}

/// Somebody with a pass for today.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectedVisitor {
    pub pass: Pass,
    /// When they last came in today.
    pub arrived_at: Option<Timestamp>,
    pub warning: Option<String>,
}

impl ExpectedVisitor {
    /// Whether they came already or still can today.
    pub fn is_current(&self, now: Timestamp, zone: &TimeZone) -> bool {
        let over = now >= self.pass.valid_until
            || self
                .pass
                .weekly
                .as_ref()
                .is_some_and(|window| window.over(now, zone));
        self.arrived_at.is_some() || !over
    }

    /// The time of day their pass starts to work.
    pub fn from(&self, zone: &TimeZone) -> Time {
        self.pass.weekly.as_ref().map_or_else(
            || zone.to_datetime(self.pass.valid_from).time(),
            |window| window.from,
        )
    }
}

/// What gate staff see for a code.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PassAssessment {
    pub pass: Option<Pass>,
    /// Why the visitor is on the watch list.
    pub warning: Option<String>,
    /// `None` means the visitor may come in.
    pub refusal: Option<Refusal>,
}

/// Forty random bits as eight characters. Only signed-in gate staff can try codes.
fn new_code() -> String {
    // The first five bytes of a version 4 UUID all come from the system's random source.
    let bytes = Uuid::new_v4().into_bytes();
    let bits = bytes[..5]
        .iter()
        .fold(0_u64, |bits, byte| bits << 8 | u64::from(*byte));
    (0..CODE_LENGTH)
        .rev()
        .map(|index| char::from(ALPHABET[(bits >> (index * 5) & 31) as usize]))
        .collect()
}

/// A code as staff typed it, in the form it is stored: without spaces and dashes, and with the
/// letters people mix up read as the digits they look like. `None` when it cannot be a code.
pub fn pass_code(typed: &str) -> Option<String> {
    let mut code = String::with_capacity(CODE_LENGTH);
    for character in typed.chars() {
        let character = match character.to_ascii_uppercase() {
            ' ' | '-' => continue,
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        };
        if code.len() == CODE_LENGTH
            || !character.is_ascii()
            || !ALPHABET.contains(&(character as u8))
        {
            return None;
        }
        code.push(character);
    }
    (code.len() == CODE_LENGTH).then_some(code)
}

#[cfg(test)]
mod tests {
    use jiff::civil::time;

    use super::*;

    const GOOD: PassStanding = PassStanding { vouched: true };

    fn at(text: &str) -> Timestamp {
        text.parse().expect("a timestamp")
    }

    fn input(weekly: Option<WeeklyWindow>) -> NewPass {
        NewPass {
            household_id: Uuid::now_v7(),
            kind: VisitorKind::Guest,
            visitor_name: "Asha".to_owned(),
            people: 2,
            vehicle: None,
            valid_from: at("2026-12-01T00:00:00Z"),
            valid_until: at("2026-12-31T00:00:00Z"),
            weekly,
        }
    }

    fn pass(weekly: Option<WeeklyWindow>) -> Pass {
        let now = at("2026-12-01T00:00:00Z");
        Pass::create(input(weekly), "A-101", Uuid::now_v7(), now).expect("valid")
    }

    #[test]
    fn a_single_pass_works_once_while_it_is_valid() {
        let pass = pass(None);
        let refusal = |standing, now| pass.refusal(standing, at(now), &TimeZone::UTC);
        assert_eq!(refusal(GOOD, "2026-12-10T00:00:00Z"), None);
        assert_eq!(
            refusal(GOOD, "2026-11-30T23:59:59Z"),
            Some(Refusal::TooEarly)
        );
        assert_eq!(
            refusal(GOOD, "2026-12-31T00:00:00Z"),
            Some(Refusal::Expired)
        );
        let left = PassStanding { vouched: false };
        assert_eq!(
            refusal(left, "2026-12-10T00:00:00Z"),
            Some(Refusal::Revoked)
        );
        let used = Pass {
            used_at: Some(at("2026-12-09T00:00:00Z")),
            ..pass.clone()
        };
        assert_eq!(
            used.refusal(GOOD, at("2026-12-10T00:00:00Z"), &TimeZone::UTC),
            Some(Refusal::Used)
        );
    }

    #[test]
    fn a_recurring_pass_follows_the_communitys_clock() {
        let window = WeeklyWindow::new(vec![Weekday::Monday], time(8, 0, 0, 0), time(10, 0, 0, 0))
            .expect("valid");
        let pass = Pass {
            used_at: Some(at("2026-12-01T03:00:00Z")),
            ..pass(Some(window))
        };
        let zone = TimeZone::get("Asia/Kolkata").expect("bundled");
        // 2026-12-07 is a Monday; Kolkata is 5:30 ahead of UTC.
        assert_eq!(pass.refusal(GOOD, at("2026-12-07T02:30:00Z"), &zone), None);
        for closed in [
            "2026-12-07T02:29:59Z",
            "2026-12-07T04:30:00Z",
            "2026-12-08T03:00:00Z",
        ] {
            assert_eq!(
                pass.refusal(GOOD, at(closed), &zone),
                Some(Refusal::OutsideHours),
                "{closed}"
            );
        }
    }

    #[test]
    fn a_night_window_belongs_to_the_day_it_starts() {
        let window = WeeklyWindow::new(vec![Weekday::Monday], time(20, 0, 0, 0), time(8, 0, 0, 0))
            .expect("valid");
        let open = |now| window.contains(at(now), &TimeZone::UTC);
        assert!(open("2026-12-07T21:00:00Z"));
        assert!(open("2026-12-08T07:59:00Z"));
        assert!(!open("2026-12-07T07:00:00Z"));
        assert!(!open("2026-12-08T21:00:00Z"));
    }

    #[test]
    fn limits_how_long_a_pass_lasts() {
        let now = at("2026-12-01T00:00:00Z");
        let create = |input| Pass::create(input, "A-101", Uuid::now_v7(), now);
        let long = NewPass {
            valid_until: at("2027-02-01T00:00:00Z"),
            ..input(None)
        };
        assert!(create(long).is_err());
        let past = NewPass {
            valid_from: at("2026-11-01T00:00:00Z"),
            valid_until: at("2026-11-02T00:00:00Z"),
            ..input(None)
        };
        assert!(create(past).is_err());
    }

    #[test]
    fn reads_codes_the_way_people_type_them() {
        let code = new_code();
        assert_eq!(code.len(), CODE_LENGTH);
        assert_eq!(pass_code(&code.to_lowercase()), Some(code));
        assert_eq!(pass_code("abcd-o1il").as_deref(), Some("ABCD0111"));
        for wrong in ["", "ABCD", "ABCDEFGHJ", "ABCDEFG!", "ABCDEFGU", "ABCDEFGé"] {
            assert_eq!(pass_code(wrong), None, "{wrong}");
        }
    }
}
