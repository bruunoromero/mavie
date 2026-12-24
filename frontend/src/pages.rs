//! Which page is open. The address has it too, so it survives a reload and the browser's
//! back button works.

use leptos::{
    ev,
    prelude::*,
    wasm_bindgen::{JsCast, JsValue, closure::Closure},
};
use mavie_rules::Page;
use web_sys::MessageEvent;

#[derive(Clone, Copy)]
pub struct Pages(RwSignal<Page>);

impl Pages {
    /// Call it once: it keeps listening for as long as the page lives.
    pub fn new() -> Self {
        let pages = Self(RwSignal::new(in_address()));
        _ = window_event_listener(ev::popstate, move |_| pages.0.set(in_address()));
        // Tapping a push while the app is open (`openPage` in service-worker.js).
        if window().is_secure_context() {
            let on_message = Closure::<dyn Fn(MessageEvent)>::new(move |message: MessageEvent| {
                let page = js_sys::Reflect::get(&message.data(), &"open".into())
                    .ok()
                    .and_then(|page| page.as_string());
                if let Some(page) = page {
                    pages.open(named(&page));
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
        pages
    }

    pub fn current(self) -> Page {
        self.0.get()
    }

    pub fn open(self, page: Page) {
        if self.0.get_untracked() == page {
            return;
        }
        let history = window().history();
        _ = history
            .and_then(|history| history.push_state_with_url(&JsValue::NULL, "", Some(path(page))));
        self.0.set(page);
    }
}

/// The service worker opens the same addresses, made from the names that `Page` has in
/// JSON. It doesn't know them, so a name and its address must stay the same.
fn path(page: Page) -> &'static str {
    match page {
        Page::Home => "/",
        Page::Notifications => "/notifications",
    }
}

fn in_address() -> Page {
    let path = window().location().pathname().unwrap_or_default();
    named(path.trim_matches('/'))
}

/// Any other name, such as one from a newer build, is home.
fn named(name: &str) -> Page {
    match name {
        "notifications" => Page::Notifications,
        _ => Page::Home,
    }
}
