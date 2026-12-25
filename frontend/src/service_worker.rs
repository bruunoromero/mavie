//! Messages to and from `service-worker.js`. `updates.rs` installs it.

use leptos::{
    prelude::*,
    task::spawn_local,
    wasm_bindgen::{JsCast, JsValue, closure::Closure},
};
use wasm_bindgen_futures::JsFuture;
use web_sys::{MessageEvent, MessagePort, ServiceWorkerRegistration};

/// Browsers offer service workers only over HTTPS and on localhost.
pub fn is_offered() -> bool {
    window().is_secure_context()
}

/// Sends a message once a service worker runs. An older one ignores what it doesn't know.
pub fn tell(message: &'static str) {
    if !is_offered() {
        return;
    }
    if let Ok(ready) = window().navigator().service_worker().ready() {
        spawn_local(async move {
            if let Ok(registration) = JsFuture::from(ready).await
                && let Some(worker) = registration
                    .unchecked_into::<ServiceWorkerRegistration>()
                    .active()
            {
                _ = worker.post_message(&message.into());
            }
        });
    }
}

/// Calls `act` with what each message has under `name`, for as long as the page lives.
pub fn listen(name: &'static str, act: impl Fn(JsValue) + 'static) {
    on_message(name, move |value, _| act(value));
}

/// The same for messages that wait for an answer, which goes to the port.
pub fn listen_and_answer(name: &'static str, act: impl Fn(JsValue, MessagePort) + 'static) {
    on_message(name, move |value, message| {
        if let Ok(port) = message.ports().get(0).dyn_into() {
            act(value, port);
        }
    });
}

fn on_message(name: &'static str, act: impl Fn(JsValue, &MessageEvent) + 'static) {
    if !is_offered() {
        return;
    }
    let on_message = Closure::<dyn Fn(MessageEvent)>::new(move |message: MessageEvent| {
        if let Ok(value) = js_sys::Reflect::get(&message.data(), &name.into())
            && !value.is_undefined()
        {
            act(value, &message);
        }
    });
    _ = window()
        .navigator()
        .service_worker()
        .add_event_listener_with_callback("message", on_message.into_js_value().unchecked_ref());
}
