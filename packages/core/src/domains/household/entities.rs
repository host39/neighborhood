use jiff::Timestamp;
use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::labels::labels;
use crate::shared::text;

const LABEL_MAX: usize = 40;
/// Square feet. Far above any home, and low enough that a bill always fits its column.
const AREA_MAX: u32 = 1_000_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Household {
    pub id: Uuid,
    /// What people call the home, for example `A-101`. Unique whatever its case.
    pub label: String,
    /// Floor area in whole square feet.
    pub area: u32,
    pub created_at: Timestamp,
    /// Set means nobody lives there for now: it gets no bills, and its passes stop working.
    pub archived_at: Option<Timestamp>,
}

impl Household {
    pub fn new(label: &str, area: u32, now: Timestamp) -> DomainResult<Self> {
        Ok(Self {
            id: Uuid::now_v7(),
            label: valid_label(label)?,
            area: valid_area(area)?,
            created_at: now,
            archived_at: None,
        })
    }
}

/// An administrator's edit. `None` leaves a field as it is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HouseholdChange {
    pub label: Option<String>,
    pub area: Option<u32>,
    pub archived: Option<bool>,
}

impl HouseholdChange {
    pub fn validate(self) -> DomainResult<Self> {
        Ok(Self {
            label: self.label.as_deref().map(valid_label).transpose()?,
            area: self.area.map(valid_area).transpose()?,
            archived: self.archived,
        })
    }
}

fn valid_label(label: &str) -> DomainResult<String> {
    text::line("label", label, LABEL_MAX)
}

fn valid_area(area: u32) -> DomainResult<u32> {
    if (1..=AREA_MAX).contains(&area) {
        Ok(area)
    } else {
        Err(
            DomainError::validation(format!("Enter an area from 1 to {AREA_MAX} square feet."))
                .with_field("area"),
        )
    }
}

/// What somebody is to a home. Everybody in it has the same rights; the gate and the household see
/// who answered as what.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Relation {
    Owner,
    Tenant,
    /// Lives with the owner or the tenant.
    Family,
}

labels!(Relation {
    Owner => "owner",
    Tenant => "tenant",
    Family => "family",
});

/// How somebody belongs to a home.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Membership {
    pub relation: Relation,
    /// Lives elsewhere. Only owners can.
    pub absent: bool,
}

impl Membership {
    pub fn new(relation: Relation, absent: bool) -> DomainResult<Self> {
        if absent && relation != Relation::Owner {
            return Err(
                DomainError::validation("Only an owner can live elsewhere.").with_field("absent")
            );
        }
        Ok(Self { relation, absent })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Member {
    pub user_id: Uuid,
    pub membership: Membership,
    pub since: Timestamp,
    /// `None` when the account is disabled.
    pub name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HouseholdDetails {
    pub household: Household,
    pub members: Vec<Member>,
}

/// A household in use with the names of the people who belong to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisteredHome {
    pub household: Household,
    pub residents: Vec<String>,
}

/// A household the caller belongs to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Home {
    pub household: Household,
    pub membership: Membership,
    /// When the caller joined. Visits before that belong to earlier residents.
    pub since: Timestamp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_the_label_and_area() {
        let now = Timestamp::UNIX_EPOCH;
        let household = Household::new(" A-101 ", 950, now).expect("valid");
        assert_eq!(household.label, "A-101");
        assert!(Household::new("", 950, now).is_err());
        assert!(Household::new("A-101", 0, now).is_err());
        assert!(Household::new("A-101", AREA_MAX + 1, now).is_err());
        let change = HouseholdChange {
            area: Some(0),
            ..HouseholdChange::default()
        };
        assert!(change.validate().is_err());
    }

    #[test]
    fn only_owners_live_elsewhere() {
        assert!(Membership::new(Relation::Owner, true).is_ok());
        assert!(Membership::new(Relation::Tenant, true).is_err());
        assert!(Membership::new(Relation::Family, false).is_ok());
    }
}
