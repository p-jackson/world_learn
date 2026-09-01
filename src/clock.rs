//! Wall-clock reactivity: the local date as a signal every screen can derive
//! from.
//!
//! Everything the app shows is derived from `(store, today)` (see
//! [`crate::session`]), so a screen that reads the date once at mount silently
//! goes stale when the local day rolls over beneath it: Home kept yesterday's
//! counts past midnight, and after a night in the background, until the app was
//! force-quit. The provider below re-reads the local date on a timer and writes
//! the signal only when the day actually changes, so readers re-run exactly once
//! per rollover.

use std::time::Duration;

use dioxus::prelude::*;
use jiff::civil::Date;

use crate::session;

/// How often the local date is re-read. Cheap — a clock read and a comparison,
/// no I/O and no re-render unless the day changed — and short enough that a
/// rollover, or a return from the background, reaches the screen promptly.
const POLL: Duration = Duration::from_secs(30);

/// Provide the reactive local date to the tree below and start the poll. Call
/// once, above the router.
pub fn use_today_provider() {
    let mut today = use_context_provider(|| Signal::new(session::today_local()));

    use_future(move || async move {
        loop {
            sleep(POLL).await;
            let now = session::today_local();
            if *today.peek() != now {
                today.set(now);
            }
        }
    });
}

/// The current local date, reactive: reading it subscribes the caller to the day
/// rolling over. Provided by [`use_today_provider`].
#[must_use]
pub fn use_today() -> Signal<Date> {
    use_context()
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep(duration: Duration) {
    tokio::time::sleep(duration).await;
}

/// wasm has no tokio timer driver; `gloo-timers` wraps `setTimeout`.
#[cfg(target_arch = "wasm32")]
async fn sleep(duration: Duration) {
    let millis = u32::try_from(duration.as_millis()).unwrap_or(u32::MAX);
    gloo_timers::future::TimeoutFuture::new(millis).await;
}
