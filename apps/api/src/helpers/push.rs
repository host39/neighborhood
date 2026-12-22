//! Sends the push alerts that are due: at once when a visitor asks, and every half minute for
//! whatever was missed, for example while the server was down.

use std::sync::Arc;
use std::time::Duration;

use neighborhood_core::{Delivery, DomainError, News, NotificationKind, PushAlert, PushService};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::MissedTickBehavior;

use crate::helpers::news::{Listener, Newsroom};

const SWEEP: Duration = Duration::from_secs(30);
/// Pauses before the next try while a push service is unavailable.
const PAUSES: [Duration; 3] = [
    Duration::from_secs(2),
    Duration::from_secs(10),
    Duration::from_secs(60),
];
/// Messages on their way at once, so one slow push service does not hold up the others.
const PARALLEL: usize = 32;

pub async fn run(push: Arc<PushService>, newsroom: Newsroom) {
    let slots = Arc::new(Semaphore::new(PARALLEL));
    let mut listener = newsroom.listen();
    let mut sweep = tokio::time::interval(SWEEP);
    sweep.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut sending = JoinSet::new();
    loop {
        tokio::select! {
            () = visitor(&mut listener) => {}
            _ = sweep.tick() => {}
        }
        // The set keeps finished tasks until they are joined.
        while sending.try_join_next().is_some() {}
        match push.due().await {
            Ok(alerts) => {
                for alert in alerts {
                    sending.spawn(deliver(Arc::clone(&push), Arc::clone(&slots), alert));
                }
            }
            Err(error) => report(&error),
        }
    }
}

/// Resolves when a visitor waits, or may have been missed.
async fn visitor(listener: &mut Listener) {
    while let Some(news) = listener.next().await {
        if let News::Notification(notification) = &*news
            && notification.kind == NotificationKind::VisitorRequest
        {
            return;
        }
    }
}

async fn deliver(push: Arc<PushService>, slots: Arc<Semaphore>, alert: PushAlert) {
    let mut pauses = PAUSES.into_iter();
    loop {
        let sent = {
            let _slot = slots.acquire().await;
            push.send(&alert).await
        };
        match sent {
            Ok(Delivery::Unavailable) => {}
            Ok(Delivery::Accepted | Delivery::Gone | Delivery::Refused) => return,
            Err(error) => return report(&error),
        }
        let Some(pause) = pauses.next() else { return };
        tokio::time::sleep(pause).await;
    }
}

fn report(error: &DomainError) {
    let source = std::error::Error::source(error).map(ToString::to_string);
    tracing::warn!(error = %error, source, "api.push.failed");
}
