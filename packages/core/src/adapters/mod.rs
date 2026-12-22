//! Implementations of core ports that need no other crate.

mod system_clock;

pub use crate::adapters::system_clock::SystemClock;
