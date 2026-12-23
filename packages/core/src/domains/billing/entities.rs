use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use jiff::{Timestamp, ToSpan};
use uuid::Uuid;

use crate::domains::household::Household;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::labels::labels;
use crate::shared::text;

/// Minor units a square foot. With the largest area, a bill stays below 2^53, which JavaScript
/// reads exactly.
const PRICE_MAX: u32 = 1_000_000_000;
const FEE_MAX: u64 = 1_000_000_000;
const CHARGE_NAME_MAX: usize = 40;
/// Keeps the largest bill exact in JavaScript too.
pub(crate) const CHARGES_MAX: usize = 5;
const REMINDER_DAYS_MAX: u8 = 14;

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
        let price = valid_price(price)?;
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

fn valid_price(price: u32) -> DomainResult<u32> {
    if (1..=PRICE_MAX).contains(&price) {
        Ok(price)
    } else {
        Err(DomainError::validation(format!(
            "Enter a price from 1 to {PRICE_MAX} in the currency's smallest unit."
        ))
        .with_field("price"))
    }
}

/// When new bills are due and what being late costs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terms {
    /// Day of the month, 1 to 28, so every month has it.
    pub due_day: u8,
    /// Minor units, owed once the due date has passed. 0 is none.
    pub late_fee: u64,
    /// Days before the due date that a household is reminded of an unpaid bill. 0 is never.
    pub reminder_days: u8,
}

impl Default for Terms {
    fn default() -> Self {
        Self {
            due_day: 10,
            late_fee: 0,
            reminder_days: 2,
        }
    }
}

impl Terms {
    pub fn new(due_day: u8, late_fee: u64, reminder_days: u8) -> DomainResult<Self> {
        let refused =
            |field, message: String| Err(DomainError::validation(message).with_field(field));
        if !(1..=28).contains(&due_day) {
            return refused("dueDay", "Enter a day from 1 to 28.".to_owned());
        }
        if late_fee > FEE_MAX {
            return refused("lateFee", format!("Enter a fee of at most {FEE_MAX}."));
        }
        if reminder_days > REMINDER_DAYS_MAX {
            return refused(
                "reminderDays",
                format!("Remind at most {REMINDER_DAYS_MAX} days before."),
            );
        }
        Ok(Self {
            due_day,
            late_fee,
            reminder_days,
        })
    }

    /// The first due day from the start of `month` on that has not passed.
    pub fn due_on(&self, month: Month, today: Date) -> Date {
        let on = |month: Date| month.saturating_add((i64::from(self.due_day) - 1).days());
        let first = on(month.first_day());
        if first >= today {
            return first;
        }
        let this_month = on(today.first_of_month());
        if this_month >= today {
            this_month
        } else {
            on(today.first_of_month().saturating_add(1.month()))
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChargeBasis {
    /// Every household pays the same.
    Home,
    /// For each square foot.
    Area,
}

labels!(ChargeBasis {
    Home => "home",
    Area => "area",
});

/// Something every new bill has on top of the maintenance: water, a sinking fund.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtraCharge {
    pub id: Uuid,
    pub name: String,
    pub basis: ChargeBasis,
    /// Minor units of the rate's currency, for the home or for each square foot.
    pub price: u32,
}

impl ExtraCharge {
    pub fn new(id: Uuid, name: &str, basis: ChargeBasis, price: u32) -> DomainResult<Self> {
        Ok(Self {
            id,
            name: text::line("name", name, CHARGE_NAME_MAX)?,
            basis,
            price: valid_price(price)?,
        })
    }

    fn line(&self, area: u32) -> BillLine {
        let times = match self.basis {
            ChargeBasis::Home => 1,
            ChargeBasis::Area => area,
        };
        BillLine {
            name: self.name.clone(),
            amount: u64::from(times) * u64::from(self.price),
        }
    }
}

/// An extra charge as it was when the bill was issued.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BillLine {
    pub name: String,
    pub amount: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaymentMethod {
    Upi,
    Bank,
    Cash,
    Cheque,
    Other,
}

labels!(PaymentMethod {
    Upi => "upi",
    Bank => "bank",
    Cash => "cash",
    Cheque => "cheque",
    Other => "other",
});

/// What an administrator noted down when the household paid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Payment {
    pub paid_on: Date,
    pub method: PaymentMethod,
    /// The late fee it included, 0 when it was in time or waived.
    pub late_fee: u64,
    pub recorded_at: Timestamp,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BillStatus {
    Due,
    Overdue,
    Paid,
    Void,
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
    pub charges: Vec<BillLine>,
    /// `area` times `price`, and the charges, in minor units.
    pub amount: u64,
    pub due_on: Date,
    /// Owed on top once `due_on` has passed.
    pub late_fee: u64,
    pub issued_at: Timestamp,
    /// When the household was last reminded.
    pub reminded_at: Option<Timestamp>,
    pub payment: Option<Payment>,
    pub voided_at: Option<Timestamp>,
    pub void_reason: Option<String>,
}

impl Bill {
    pub fn issue(
        household: &Household,
        rate: &Rate,
        charges: &[ExtraCharge],
        run: IssueRun,
    ) -> Self {
        let charges: Vec<BillLine> = charges
            .iter()
            .map(|charge| charge.line(household.area))
            .collect();
        let extra: u64 = charges.iter().map(|line| line.amount).sum();
        Self {
            id: Uuid::now_v7(),
            household_id: household.id,
            household_label: household.label.clone(),
            month: run.month,
            area: household.area,
            price: rate.price,
            currency: rate.currency.clone(),
            amount: u64::from(household.area) * u64::from(rate.price) + extra,
            charges,
            due_on: run.due_on,
            late_fee: run.late_fee,
            issued_at: run.now,
            reminded_at: None,
            payment: None,
            voided_at: None,
            void_reason: None,
        }
    }

    pub fn status(&self, today: Date) -> BillStatus {
        if self.voided_at.is_some() {
            BillStatus::Void
        } else if self.payment.is_some() {
            BillStatus::Paid
        } else if self.due_on < today {
            BillStatus::Overdue
        } else {
            BillStatus::Due
        }
    }

    /// What the household still has to pay.
    pub fn owed(&self, today: Date) -> u64 {
        match self.status(today) {
            BillStatus::Due => self.amount,
            BillStatus::Overdue => self.amount + self.late_fee,
            BillStatus::Paid | BillStatus::Void => 0,
        }
    }

    /// The payment an administrator notes down for this bill.
    pub fn pay(
        &self,
        paid_on: Date,
        method: PaymentMethod,
        waive_late_fee: bool,
        today: Date,
        now: Timestamp,
    ) -> DomainResult<Payment> {
        if paid_on > today {
            return Err(
                DomainError::validation("A payment cannot be in the future.").with_field("paidOn"),
            );
        }
        let late = paid_on > self.due_on && !waive_late_fee;
        Ok(Payment {
            paid_on,
            method,
            late_fee: if late { self.late_fee } else { 0 },
            recorded_at: now,
        })
    }
}

/// What the bills of one run have in common.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IssueRun {
    pub month: Month,
    pub due_on: Date,
    pub late_fee: u64,
    pub now: Timestamp,
}

/// Which bills a list shows by what is owed on them. Withdrawn bills are in none of these.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Standing {
    Unpaid,
    /// Unpaid and due before this day.
    Overdue(Date),
    Paid,
}

/// How a home stands with its bills.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HomeStanding {
    pub household_id: Uuid,
    pub household_label: String,
    /// Bills that were paid after their due date, or are overdue now.
    pub late: u32,
    pub overdue: u32,
    /// Everything unpaid, with late fees, in minor units.
    pub owed: u64,
    pub currency: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BillFilter {
    /// `None` is every household.
    pub households: Option<Vec<Uuid>>,
    pub month: Option<Month>,
    pub standing: Option<Standing>,
}

/// What one run of issuing did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IssueSummary {
    pub issued: u32,
    pub amount: u64,
}

/// What a run of issuing would do.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuePreview {
    pub homes: u32,
    pub amount: u64,
    pub smallest: u64,
    pub largest: u64,
    pub currency: String,
    pub due_on: Date,
}

/// The money of the community at a glance, in the currency of the month.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BillingSummary {
    pub currency: String,
    /// The standing bills of the month.
    pub billed: u64,
    /// What was paid on them, with late fees.
    pub collected: u64,
    /// Over every month.
    pub overdue_homes: u32,
    pub overdue_amount: u64,
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn reads_and_writes_months() {
        let month: Month = "2026-02".parse().expect("valid");
        assert_eq!(month.to_string(), "2026-02");
        assert_eq!(month.first_day(), date(2026, 2, 1));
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

    fn run(due_on: Date) -> IssueRun {
        IssueRun {
            month: Month::containing(due_on),
            due_on,
            late_fee: 20_000,
            now: Timestamp::UNIX_EPOCH,
        }
    }

    #[test]
    fn bills_are_due_on_a_day_that_has_not_passed() {
        let terms = Terms::default();
        let month = "2026-12".parse().expect("valid");
        for (today, due) in [
            (date(2026, 11, 28), date(2026, 12, 10)),
            (date(2026, 12, 10), date(2026, 12, 10)),
            (date(2026, 12, 11), date(2027, 1, 10)),
            (date(2027, 3, 2), date(2027, 3, 10)),
        ] {
            assert_eq!(terms.due_on(month, today), due, "{today}");
        }
        assert!(Terms::new(29, 0, 2).is_err());
        assert!(Terms::new(0, 0, 2).is_err());
        assert!(Terms::new(28, 0, 15).is_err());
    }

    #[test]
    fn extra_charges_and_late_fees_add_up() {
        let due = date(2026, 12, 10);
        let run = run(due);
        let rate = Rate::new(run.month, 300, "INR").expect("valid");
        let household = Household::new("A-101", 1_000, run.now).expect("valid");
        let charge = |name, basis, price| {
            ExtraCharge::new(Uuid::now_v7(), name, basis, price).expect("valid")
        };
        let charges = [
            charge("Water", ChargeBasis::Home, 40_000),
            charge("Sinking Fund", ChargeBasis::Area, 50),
        ];
        let mut bill = Bill::issue(&household, &rate, &charges, run);
        assert_eq!(bill.amount, 300_000 + 40_000 + 50_000);
        assert_eq!(
            (bill.status(due), bill.owed(due)),
            (BillStatus::Due, 390_000)
        );
        let late = date(2026, 12, 11);
        assert_eq!(bill.status(late), BillStatus::Overdue);
        assert_eq!(bill.owed(late), 410_000);

        let pay = |on, waive| bill.pay(on, PaymentMethod::Upi, waive, late, run.now);
        assert_eq!(pay(due, false).expect("in time").late_fee, 0);
        assert_eq!(pay(late, true).expect("waived").late_fee, 0);
        assert!(pay(date(2026, 12, 12), false).is_err());
        let payment = pay(late, false).expect("late");
        assert_eq!(payment.late_fee, 20_000);
        bill.payment = Some(payment);
        assert_eq!((bill.status(late), bill.owed(late)), (BillStatus::Paid, 0));
    }

    #[test]
    fn a_bill_is_area_times_price() {
        let now = Timestamp::UNIX_EPOCH;
        let run = run(date(2026, 12, 10));
        let month = "2026-12".parse().expect("valid");
        let rate = Rate::new(month, 325, "INR").expect("valid");
        let small = Household::new("A-101", 950, now).expect("valid");
        let large = Household::new("A-102", 1_400, now).expect("valid");
        assert_eq!(Bill::issue(&small, &rate, &[], run).amount, 308_750);
        assert_eq!(Bill::issue(&large, &rate, &[], run).amount, 455_000);
    }

    #[test]
    fn the_largest_bill_stays_exact_in_javascript() {
        let now = Timestamp::UNIX_EPOCH;
        let month = "2026-12".parse().expect("valid");
        let rate = Rate::new(month, PRICE_MAX, "INR").expect("valid");
        let household = Household::new("A-101", 1_000_000, now).expect("valid");
        let charge = ExtraCharge::new(Uuid::now_v7(), "Fund", ChargeBasis::Area, PRICE_MAX);
        let charges = vec![charge.expect("valid"); CHARGES_MAX];
        let bill = Bill::issue(&household, &rate, &charges, run(date(2026, 12, 10)));
        assert!(bill.amount + FEE_MAX < 1 << 53);
    }

    #[test]
    fn refuses_free_rates_and_unknown_currencies() {
        let month = "2026-12".parse().expect("valid");
        assert!(Rate::new(month, 0, "INR").is_err());
        assert!(Rate::new(month, 1, "inr").is_err());
        assert!(Rate::new(month, 1, "RUPEE").is_err());
    }
}
