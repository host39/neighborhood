use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

use crate::domains::household::Household;
use crate::shared::errors::{DomainError, DomainResult};

/// Minor units a square foot. With the largest area, a bill stays below 2^53, which JavaScript
/// reads exactly.
const PRICE_MAX: u32 = 1_000_000_000;

/// A calendar month, written `2026-12`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Month(Date);

impl Month {
    /// The month `date` falls in.
    pub fn containing(date: Date) -> Self {
        Self(date.first_of_month())
    }

    pub fn first_day(self) -> Date {
        self.0
    }
}

impl fmt::Display for Month {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}", self.0.year(), self.0.month())
    }
}

impl FromStr for Month {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let shaped = value.len() == 7
            && value.bytes().enumerate().all(|(index, byte)| {
                if index == 4 {
                    byte == b'-'
                } else {
                    byte.is_ascii_digit()
                }
            });
        shaped
            .then(|| format!("{value}-01").parse::<Date>().ok())
            .flatten()
            .filter(|date| date.year() >= 2000)
            .map(Self)
            .ok_or_else(|| {
                DomainError::validation("Enter a month as YYYY-MM, for example 2026-12.")
                    .with_field("month")
            })
    }
}

/// The price of a square foot from `month` on, until a later rate replaces it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rate {
    pub month: Month,
    /// Minor units of `currency` (paise, cents) a square foot.
    pub price: u32,
    /// ISO 4217 code.
    pub currency: String,
}

impl Rate {
    pub fn new(month: Month, price: u32, currency: &str) -> DomainResult<Self> {
        if !(1..=PRICE_MAX).contains(&price) {
            return Err(DomainError::validation(format!(
                "Enter a price from 1 to {PRICE_MAX} in the currency's smallest unit."
            ))
            .with_field("price"));
        }
        if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(DomainError::validation(
                "Enter a currency as its three-letter code, for example INR.",
            )
            .with_field("currency"));
        }
        Ok(Self {
            month,
            price,
            currency: currency.to_owned(),
        })
    }
}

/// An issued bill. It keeps the area and price it was worked out from, so later changes to either
/// never change or obscure it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bill {
    pub id: Uuid,
    pub household_id: Uuid,
    pub household_label: String,
    pub month: Month,
    pub area: u32,
    pub price: u32,
    pub currency: String,
    /// `area` times `price`, in minor units.
    pub amount: u64,
    pub issued_at: Timestamp,
    pub voided_at: Option<Timestamp>,
    pub void_reason: Option<String>,
}

impl Bill {
    pub fn issue(household: &Household, month: Month, rate: &Rate, now: Timestamp) -> Self {
        Self {
            id: Uuid::now_v7(),
            household_id: household.id,
            household_label: household.label.clone(),
            month,
            area: household.area,
            price: rate.price,
            currency: rate.currency.clone(),
            amount: u64::from(household.area) * u64::from(rate.price),
            issued_at: now,
            voided_at: None,
            void_reason: None,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BillFilter {
    /// `None` is every household.
    pub households: Option<Vec<Uuid>>,
    pub month: Option<Month>,
}

/// What one run of issuing did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IssueSummary {
    pub issued: u32,
    pub amount: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_months() {
        let month: Month = "2026-02".parse().expect("valid");
        assert_eq!(month.to_string(), "2026-02");
        assert_eq!(month.first_day(), jiff::civil::date(2026, 2, 1));
        for value in [
            "2026-13",
            "2026-2",
            "26-02",
            "2026-02-01",
            "+026-02",
            "",
            "1999-12",
        ] {
            assert!(value.parse::<Month>().is_err(), "{value}");
        }
    }

    #[test]
    fn a_bill_is_area_times_price() {
        let now = Timestamp::UNIX_EPOCH;
        let month = "2026-12".parse().expect("valid");
        let rate = Rate::new(month, 325, "INR").expect("valid");
        let small = Household::new("A-101", 950, now).expect("valid");
        let large = Household::new("A-102", 1_400, now).expect("valid");
        assert_eq!(Bill::issue(&small, month, &rate, now).amount, 308_750);
        assert_eq!(Bill::issue(&large, month, &rate, now).amount, 455_000);
    }

    #[test]
    fn the_largest_bill_stays_exact_in_javascript() {
        let now = Timestamp::UNIX_EPOCH;
        let month = "2026-12".parse().expect("valid");
        let rate = Rate::new(month, PRICE_MAX, "INR").expect("valid");
        let household = Household::new("A-101", 1_000_000, now).expect("valid");
        assert!(Bill::issue(&household, month, &rate, now).amount < 1 << 53);
    }

    #[test]
    fn refuses_free_rates_and_unknown_currencies() {
        let month = "2026-12".parse().expect("valid");
        assert!(Rate::new(month, 0, "INR").is_err());
        assert!(Rate::new(month, 1, "inr").is_err());
        assert!(Rate::new(month, 1, "RUPEE").is_err());
    }
}
