//! When each push arrived is kept by `service-worker.js` until the backend knows. The app
//! only asks it to try again, and hears when that changed the log.

use leptos::{
    prelude::*,
    task::spawn_local,
    wasm_bindgen::{JsCast, closure::Closure},
};
use wasm_bindgen_futures::JsFuture;
use web_sys::{MessageEvent, ServiceWorkerRegistration};

/// Asks for a new try. Nothing happens if there is nothing to report.
pub fn report() {
    // Browsers offer service workers only over HTTPS and on localhost.
    if !window().is_secure_context() {
        return;
    }
    if let Ok(ready) = window().navigator().service_worker().ready() {
        spawn_local(async move {
            if let Ok(registration) = JsFuture::from(ready).await
                && let Some(worker) = registration
                    .unchecked_into::<ServiceWorkerRegistration>()
                    .active()
            {
                _ = worker.post_message(&"report".into());
            }
        });
    }
}

/// Turns true each time the backend has learned something that no screen shows yet.
///
/// Call it once: it keeps listening for as long as the page lives.
pub fn watch_for_reports() -> RwSignal<bool> {
    let reported = RwSignal::new(false);
    if window().is_secure_context() {
        let on_message = Closure::<dyn Fn(MessageEvent)>::new(move |message: MessageEvent| {
            if js_sys::Reflect::has(&message.data(), &"reported".into()).unwrap_or(false) {
                reported.set(true);
            }
        });
        _ = window()
            .navigator()
            .service_worker()
            .add_event_listener_with_callback(
                "message",
                on_message.into_js_value().unchecked_ref(),
            );
    }
    reported
}
