//! Hourly work: reminders of bills that are due soon, and the cleanup of ended sessions and of
//! visitors, notifications and push subscriptions past their retention.

use std::time::Duration;

use neighborhood_core::DomainResult;

use crate::config::AppState;
use crate::helpers::auth::Identity;

const INTERVAL: Duration = Duration::from_secs(60 * 60);

/// Works now and every hour. What fails is tried again an hour later.
pub async fn run(state: AppState, identity: Identity) {
    let mut hourly = tokio::time::interval(INTERVAL);
    loop {
        hourly.tick().await;
        report("bill reminders", state.billing.remind_due().await);
        report("sessions", identity.purge().await);
        report("visitors", state.gate.purge().await);
        report("notifications", state.notifications.purge().await);
        report("push subscriptions", state.push.purge().await);
    }
}

fn report(what: &'static str, result: DomainResult<u64>) {
    match result {
        Ok(count) => tracing::debug!(what, count, "api.hourly.done"),
        Err(error) => {
            let source = std::error::Error::source(&error).map(ToString::to_string);
            tracing::warn!(what, error = %error, source, "api.hourly.failed");
        }
    }
}
