//! Which page is open. The address has it too, so it survives a reload and the browser's
//! back button works.

use crate::service_worker::{listen, tell};
use leptos::{ev, prelude::*, wasm_bindgen::JsValue};
use mavie_rules::{FROM_PUSH, Page};

#[derive(Clone, Copy)]
pub struct Pages {
    current: RwSignal<Page>,
    /// Goes off each time a tapped push opened a page, also the one that was already open.
    pub tapped: Trigger,
    /// Whether the app was loaded by a tapped push, as iPhones do it: they tell nobody but the
    /// address, also when the app was open.
    pub loaded_by_push: bool,
}

impl Pages {
    /// Call it once: it keeps listening for as long as the page lives.
    pub fn new() -> Self {
        let pages = Self {
            current: RwSignal::new(in_address()),
            tapped: Trigger::new(),
            loaded_by_push: window().location().search().as_deref() == Ok(FROM_PUSH),
        };
        if pages.loaded_by_push {
            // Said once: a reload isn't another tap.
            pages.replace(in_address());
        }
        _ = window_event_listener(ev::popstate, move |_| pages.current.set(in_address()));
        // A tapped push asks for a page (`openPage` in service-worker.js). It is kept there
        // until this app takes it, because a message only reaches a running app.
        listen("open", move |page| {
            if let Some(page) = page.as_string() {
                pages.open(Page::at(&format!("/{page}")));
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

    /// Whether the home is in view, which also asks about meals, and no page lies over it.
    pub fn shows_home(self) -> bool {
        matches!(self.current(), Page::Home | Page::Meals)
    }

    /// Where a page that can be opened from several leads back to. The browser keeps it with
    /// the page, so it is right also after going back to one, or a reload.
    pub fn opened_from(self) -> Page {
        let path = window().history().and_then(|history| history.state());
        let path = path.ok().and_then(|path| path.as_string());
        path.map_or(Page::Home, |path| Page::at(&path))
    }

    pub fn open(self, page: Page) {
        let current = self.current.get_untracked();
        if current == page {
            return;
        }
        let opened_from = current.path().into();
        let history = window().history();
        _ = history
            .and_then(|history| history.push_state_with_url(&opened_from, "", Some(page.path())));
        self.current.set(page);
    }

    /// Opens a page in place of the current one, which going back then skips.
    pub fn replace(self, page: Page) {
        let history = window().history();
        _ = history.and_then(|history| {
            history.replace_state_with_url(&JsValue::NULL, "", Some(page.path()))
        });
        self.current.set(page);
    }
}

fn in_address() -> Page {
    Page::at(&window().location().pathname().unwrap_or_default())
}
