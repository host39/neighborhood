//! Persistence: Postgres client, environment parsing, migrations, seed, and the `sqlx`
//! implementations of the repository traits defined in `neighborhood-core`.
//!
//! Startup and manual commands share the embedded migrations. Seed data stays separate.

pub mod client;
pub mod config;
pub mod env;
pub mod news;
pub mod operations;
pub mod repositories;
pub mod types;

pub use crate::client::{create_pool, ping};
pub use crate::env::{Env, EnvError, EnvParser};
pub use crate::news::NewsFeed;
pub use crate::types::{DbConfig, DbPool, DbSsl, ReadonlyConfig};
