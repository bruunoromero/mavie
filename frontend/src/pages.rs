//! Which page is open. The address has it too, so it survives a reload and the browser's
//! back button works.

use crate::service_worker::{listen, tell};
use leptos::{ev, prelude::*, wasm_bindgen::JsValue};
use mavie_rules::Page;

#[derive(Clone, Copy)]
pub struct Pages {
    current: RwSignal<Page>,
    /// Goes off each time a tapped push opened a page, also the one that was already open.
    pub tapped: Trigger,
}

impl Pages {
    /// Call it once: it keeps listening for as long as the page lives.
    pub fn new() -> Self {
        let pages = Self {
            current: RwSignal::new(in_address()),
            tapped: Trigger::new(),
        };
        _ = window_event_listener(ev::popstate, move |_| pages.current.set(in_address()));
        // A tapped push asks for a page (`openPage` in service-worker.js). It is kept there
        // until this app takes it, because a message only reaches a running app.
        listen("open", move |page| {
            if let Some(page) = page.as_string() {
                pages.open(named(&page));
                pages.tapped.notify();
            }
        });
        let take = || tell("take-page");
        listen("page_waiting", move |_| take());
        _ = window_event_listener(ev::visibilitychange, move |_| {
            if !document().hidden() {
                take();
            }
        });
        take();
        pages
    }

    pub fn current(self) -> Page {
        self.current.get()
    }

    pub fn open(self, page: Page) {
        if self.current.get_untracked() == page {
            return;
        }
        let history = window().history();
        _ = history
            .and_then(|history| history.push_state_with_url(&JsValue::NULL, "", Some(path(page))));
        self.current.set(page);
    }

    /// Opens a page in place of the current one, which going back then skips.
    pub fn replace(self, page: Page) {
        let history = window().history();
        _ = history.and_then(|history| {
            history.replace_state_with_url(&JsValue::NULL, "", Some(path(page)))
        });
        self.current.set(page);
    }
}

/// The service worker opens the same addresses, made from the names that `Page` has in
/// JSON. It doesn't know them, so a name and its address must stay the same.
fn path(page: Page) -> &'static str {
    match page {
        Page::Home => "/",
        Page::Notifications => "/notifications",
        Page::Fuel => "/fuel",
        Page::WriteFuel => "/write_fuel",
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
        "fuel" => Page::Fuel,
        "write_fuel" => Page::WriteFuel,
        _ => Page::Home,
    }
}
