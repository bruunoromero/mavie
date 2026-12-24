//! When each push arrived is kept by `service-worker.js` until the backend knows. The app
//! only asks it to try again, and hears when that changed the log.

use crate::service_worker::{listen, tell};
use leptos::prelude::*;

/// Asks for a new try. Nothing happens if there is nothing to report.
pub fn report() {
    tell("report");
}

/// Turns true each time the backend has learned something that no screen shows yet.
///
/// Call it once: it keeps listening for as long as the page lives.
pub fn watch_for_reports() -> RwSignal<bool> {
    let reported = RwSignal::new(false);
    listen("reported", move |_| reported.set(true));
    reported
}
