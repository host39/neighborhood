use jiff::{Timestamp, Unit};

use crate::ports::clock::Clock;

/// The system time in whole microseconds, the precision Postgres keeps, so a value reads back as
/// it was written.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        let now = Timestamp::now();
        now.round(Unit::Microsecond).unwrap_or(now)
    }
}
