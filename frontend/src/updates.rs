//! Installs `service-worker.js`, which opens the app offline, and notices new builds.

use leptos::{
    ev,
    prelude::*,
    task::spawn_local,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::EventTarget,
};
use wasm_bindgen_futures::JsFuture;
use web_sys::{ServiceWorker, ServiceWorkerRegistration, ServiceWorkerState};

/// Turns true once a newer build has taken over and a reload will show it.
///
/// Call it once: it keeps watching for as long as the page lives.
pub fn watch_for_updates() -> ReadSignal<bool> {
    let (outdated, set_outdated) = signal(false);
    // Browsers offer service workers only over HTTPS and on localhost.
    if window().is_secure_context() {
        spawn_local(async move {
            let container = window().navigator().service_worker();
            // Without it the app still works, only not offline.
            if let Ok(registration) = JsFuture::from(container.register("/service-worker.js")).await
            {
                watch(registration.unchecked_into(), set_outdated);
            }
        });
    }
    outdated
}

fn watch(registration: ServiceWorkerRegistration, outdated: WriteSignal<bool>) {
    let switch_to_new = {
        let registration = registration.clone();
        move || {
            // The very first worker has nothing to replace.
            if registration.active().is_none() {
                return;
            }
            if let Some(worker) = registration.waiting().or(registration.installing()) {
                switch_to(worker, outdated);
            }
        }
    };
    // Opening the app already looks for a new build, and may have found one by now.
    switch_to_new();
    listen(&registration, "updatefound", switch_to_new);

    // A Home Screen app is resumed rather than reopened, so look again each time.
    _ = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden()
            && let Ok(update) = registration.update()
        {
            // Fails when offline; the next time will do.
            spawn_local(async move { _ = JsFuture::from(update).await });
        }
    });
}

fn switch_to(worker: ServiceWorker, outdated: WriteSignal<bool>) {
    let advance = {
        let worker = worker.clone();
        move || match worker.state() {
            ServiceWorkerState::Installed => _ = worker.post_message(&"take-over".into()),
            ServiceWorkerState::Activated => outdated.set(true),
            _ => {}
        }
    };
    advance();
    listen(&worker, "statechange", advance);
}

/// Listens for as long as the page lives.
fn listen(target: &EventTarget, event: &str, listener: impl Fn() + 'static) {
    let listener = Closure::<dyn Fn()>::new(listener).into_js_value();
    _ = target.add_event_listener_with_callback(event, listener.unchecked_ref());
}
