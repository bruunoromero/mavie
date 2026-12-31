//! Which page is open. Opening one adds no step to the browser's history, because on an iPhone a
//! swipe from the edge would go back through those. The address names the page, and the browser
//! keeps the pages below it with that, so both survive a reload.

use crate::{
    page_frame::FRAME_ID,
    service_worker::{listen, listen_and_answer, tell},
};
use leptos::{
    ev,
    prelude::*,
    wasm_bindgen::{JsCast, JsValue},
    web_sys::{Element, HtmlElement},
};
use mavie_rules::{FROM_PUSH, Page};

#[derive(Clone, Copy)]
pub struct Pages {
    pub current: RwSignal<Page>,
    /// The pages that the current one was opened over, the lowest first. All of them lie over
    /// the home, which isn't named.
    below: RwSignal<Vec<Page>>,
    /// The section of the times page to scroll into view when it opens.
    times_section: RwSignal<Option<&'static str>>,
    /// Goes off each time a tapped push opened a page, also the one that was already open.
    pub tapped: Trigger,
    /// Goes off after `tapped` where an iPhone would have loaded the app again.
    pub tapped_on_phone: Trigger,
    /// Whether the app was loaded by a tapped push, as iPhones do it: they tell nobody but the
    /// address, also when the app was open.
    pub loaded_by_push: bool,
}

impl Pages {
    /// Call it once: it keeps listening for as long as the page lives.
    pub fn new() -> Self {
        let pages = Self {
            current: RwSignal::new(in_address()),
            below: RwSignal::new(kept_below()),
            times_section: RwSignal::new(None),
            tapped: Trigger::new(),
            tapped_on_phone: Trigger::new(),
            loaded_by_push: window().location().search().as_deref() == Ok(FROM_PUSH),
        };
        if pages.loaded_by_push {
            // Said once: a reload isn't another tap.
            pages.replace(in_address());
        }
        // Mavie adds no steps, but the browser may.
        _ = window_event_listener(ev::popstate, move |_| {
            leave_field();
            let page = in_address();
            if page != Page::Times {
                pages.times_section.set(None);
            }
            pages.below.set(kept_below());
            pages.current.set(page);
        });
        // A tapped push asks for a page (`openPage` in service-worker.js). It is kept there
        // until this app takes it, because a message only reaches a running app.
        listen("open", move |page| {
            if let Some(page) = page.as_string() {
                pages.open_tapped(&format!("/{page}"));
            }
        });
        let take = || tell("take-page");
        listen("page_waiting", move |_| take());
        pages.take_loads_of_pushes();
        _ = window_event_listener(ev::visibilitychange, move |_| {
            if !document().hidden() {
                take();
            }
        });
        take();
        pages
    }

    /// An iPhone loads the address of a tapped push over the open app, which would leave a step
    /// behind. The service worker holds that load up to ask whether this app opens the page
    /// itself (`isTaken` in service-worker.js). Without an answer the load goes on.
    fn take_loads_of_pushes(self) {
        let asked = StoredValue::new_local(None);
        let answer = move || {
            // Not out of sight, where the owner would be left without the page.
            if !document().hidden()
                && let Some((path, port)) = asked.try_update_value(Option::take).flatten()
            {
                let (path, port): (String, web_sys::MessagePort) = (path, port);
                self.open_tapped(&path);
                self.tapped_on_phone.notify();
                _ = port.post_message(&JsValue::TRUE);
            }
        };
        listen_and_answer("tapped", move |path, port| {
            asked.set_value(path.as_string().zip(Some(port)));
            answer();
        });
        _ = window_event_listener(ev::visibilitychange, move |_| answer());
        // The load went on. The browser may show this page again much later.
        _ = window_event_listener(ev::pagehide, move |_| asked.set_value(None));
    }

    /// The page wasn't opened from the one that happens to be open, so it doesn't lead back there.
    fn open_tapped(self, path: &str) {
        let page = Page::at(path);
        let is_open = self.current.get_untracked() == page;
        if is_open || self.below.with_untracked(|below| below.contains(&page)) {
            self.open(page);
        } else {
            self.show(page, Vec::new());
        }
        self.tapped.notify();
    }

    pub fn current(self) -> Page {
        self.current.get()
    }

    /// All that lie over the home, the lowest first. Each but the first was opened from the one
    /// before it, and so is an inner page.
    pub fn stack(self) -> Vec<Page> {
        let mut stack = self.below.get();
        stack.extend(Some(self.current()).filter(|page| !is_home(*page)));
        stack
    }

    /// Whether the home is in view, which also asks about meals, and no page lies over it.
    pub fn shows_home(self) -> bool {
        is_home(self.current())
    }

    /// Opens a page over the current one, or goes back to it if it is below.
    pub fn open(self, page: Page) {
        let current = self.current.get_untracked();
        if current == page {
            return;
        }
        let mut below = self.below.get_untracked();
        below.push(current);
        self.show(page, below);
    }

    /// Opens the times page and asks it to scroll to `section`.
    pub fn open_times_at(self, section: &'static str) {
        self.times_section.set(Some(section));
        self.open(Page::Times);
    }

    /// The section of the times page waiting to be scrolled into view.
    pub fn times_section(self) -> RwSignal<Option<&'static str>> {
        self.times_section
    }

    /// Opens a page in place of the current one.
    pub fn replace(self, page: Page) {
        self.show(page, self.below.get_untracked());
    }

    /// Goes back to where the current page was opened from. What is being typed stays for the next
    /// time.
    pub fn close(self) {
        self.replace(
            self.below
                .with_untracked(|below| below.last().copied().unwrap_or(Page::Home)),
        );
    }

    /// Whether the current page was opened straight from the home.
    pub fn lies_over_home(self) -> bool {
        self.below.with_untracked(Vec::is_empty)
    }

    /// Goes back to the home. What is being typed stays for the next time.
    pub fn close_all(self) {
        self.replace(Page::Home);
    }

    fn show(self, page: Page, mut below: Vec<Page>) {
        leave_field();
        if page != Page::Times {
            self.times_section.set(None);
        }
        if is_home(page) {
            below.clear();
        }
        below.retain(|page| can_lie_below(*page));
        // Whatever lay over it is closed.
        if let Some(at) = below.iter().position(|it| *it == page) {
            below.truncate(at);
        }
        let paths: Vec<_> = below.iter().map(|page| page.path()).collect();
        // Browsers refuse too many of these in a short time. Then only a reload goes elsewhere.
        _ = window().history().and_then(|history| {
            history.replace_state_with_url(&paths.join(" ").into(), "", Some(page.path()))
        });
        self.below.set(below);
        self.current.set(page);
    }
}

/// Leaves the field that has the focus, if it is in a page or on the home. Call it before that
/// goes: what was typed into a setting is saved once its field is left, and iPhones don't tell a
/// field so that is taken out of the document, or when a button is tapped.
pub fn leave_field() {
    leave("input, select, textarea");
}

/// The same before only what the backend said goes. A note that is being written stays then, and
/// with it the keyboard and dictation.
pub fn leave_setting() {
    leave("input, select");
}

fn leave(kinds: &str) {
    let is_left = |field: &Element| {
        let page = field.closest(&format!("#{FRAME_ID}, #home"));
        page.is_ok_and(|page| page.is_some()) && field.matches(kinds) == Ok(true)
    };
    if let Some(field) = document().active_element().filter(is_left) {
        _ = field.unchecked_into::<HtmlElement>().blur();
    }
}

fn is_home(page: Page) -> bool {
    matches!(page, Page::Home | Page::Meals)
}

/// Nothing goes back to the editor: a note is opened anew each time, from the list. Nothing is
/// opened from a Workout either.
fn can_lie_below(page: Page) -> bool {
    !is_home(page) && !matches!(page, Page::WriteFuel | Page::Workout)
}

fn in_address() -> Page {
    Page::at(&window().location().pathname().unwrap_or_default())
}

/// What `show` kept.
fn kept_below() -> Vec<Page> {
    let kept = window().history().and_then(|history| history.state());
    let kept = kept.ok().and_then(|kept| kept.as_string());
    let pages = kept.unwrap_or_default();
    let pages = pages.split_whitespace().map(Page::at);
    pages.filter(|page| can_lie_below(*page)).collect()
}
