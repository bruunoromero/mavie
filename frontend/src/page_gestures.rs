//! What a finger does with a whole page. One that is pulled down follows the finger, and then
//! leaves for the home or springs back.
//!
//! A touch does one thing until every finger is up. Which one is decided when it has moved
//! [`DECIDES_AT`], and never again: iPhones don't let a page take over from a scroll that has
//! begun, and a list that reaches its top must not start to pull the page. The page is only ever
//! moved by `transform`, straight from the touch: nothing in it is drawn or laid out again.

use crate::{motion::wants_stillness, pages::Pages};
use leptos::{
    ev, html,
    prelude::*,
    wasm_bindgen::JsCast,
    web_sys::{
        DomMatrixReadOnly, Element, HtmlElement, HtmlInputElement, HtmlTextAreaElement, TouchEvent,
    },
};
use std::time::Duration;

/// In pixels. iPhones begin to scroll at about 10, which the page has to forestall. But a touch
/// that it has taken taps nothing any more, and no finger holds quite still for a tap.
const DECIDES_AT: f64 = 6.;

/// The speed of a finger is that of its last moments, in milliseconds, so that one that rested
/// before it let go has none.
const SPEED_OVER: f64 = 100.;
/// In pixels per millisecond.
const FLICK: f64 = 0.5;
const FLICKED_AT_LEAST: f64 = 24.;
/// A finger that goes back up this fast wants the page to stay, however far down it is.
const GOING_BACK: f64 = -0.1;

/// How long the page moves by itself, in milliseconds. Never quite a number of frames, of which
/// phones show up to 120 a second: WebKit was seen to draw an early frame again if one falls right
/// before the end, and the page flashed.
const SETTLES_IN: f64 = 36.5 * FRAME;
const LEAVES_IN_AT_LEAST: f64 = 14.5 * FRAME;
const FRAME: f64 = 1000. / 120.;

#[derive(Clone, Copy)]
pub struct PageGestures {
    page: NodeRef<html::Main>,
    pages: Pages,
    touch: StoredValue<Touch>,
    /// Whether the page is on its way out. It closes once it is out of sight.
    is_leaving: StoredValue<bool>,
}

#[derive(Clone, Default)]
enum Touch {
    /// There is none, or it isn't the page's.
    #[default]
    NotOurs,
    /// It may still become anything. Holds where it began.
    Undecided {
        x: f64,
        y: f64,
    },
    Pull(Pull),
}

#[derive(Clone)]
struct Pull {
    /// Where the finger would be with the page in its place.
    from: f64,
    height: f64,
    /// Where the finger was in its last moments, and when, the newest last.
    path: Vec<(f64, f64)>,
}

impl Pull {
    fn follow(&mut self, y: f64, now: f64) {
        self.path.retain(|(_, at)| now - at <= SPEED_OVER);
        self.path.push((y, now));
    }

    /// How far down the page is. It never goes up past its place.
    fn offset(&self) -> f64 {
        self.path.last().map_or(0., |(y, _)| y - self.from).max(0.)
    }

    /// How fast the finger was when it let go. Downwards is positive.
    fn speed(&self, now: f64) -> f64 {
        let lately = self.path.iter().find(|(_, at)| now - at <= SPEED_OVER);
        match (lately, self.path.last()) {
            (Some((from, began)), Some((to, ended))) if ended > began => {
                (to - from) / (ended - began)
            }
            _ => 0.,
        }
    }

    fn leaves(&self, speed: f64) -> bool {
        let offset = self.offset();
        let is_far = offset + speed * SPEED_OVER > self.height / 3.;
        let is_flick = speed > FLICK && offset >= FLICKED_AT_LEAST;
        speed > GOING_BACK && (is_far || is_flick)
    }
}

impl PageGestures {
    /// Call it in the component that shows `page`, and give it every touch there.
    pub fn new(page: NodeRef<html::Main>, pages: Pages) -> Self {
        let gestures = Self {
            page,
            pages,
            touch: StoredValue::new(Touch::NotOurs),
            is_leaving: StoredValue::new(false),
        };
        let hidden = window_event_listener(ev::visibilitychange, move |_| {
            if document().hidden() {
                gestures.give_up();
            }
        });
        // A second finger, also on what the page has uncovered.
        let second = window_event_listener(ev::touchstart, move |event| {
            if only_finger(&event).is_none() {
                gestures.give_up();
            }
        });
        // It asks for a page, maybe for the very one that is just leaving.
        Effect::new(move |was_tapped: Option<()>| {
            pages.tapped.track();
            if was_tapped.is_some() {
                gestures.give_up();
                gestures.come_back();
            }
        });
        on_cleanup(move || {
            hidden.remove();
            second.remove();
        });
        gestures
    }

    /// Whether the page follows the finger that is down. Then that finger holds nothing in it.
    pub fn has_touch(self) -> bool {
        self.touch
            .with_value(|touch| matches!(touch, Touch::Pull(_)))
    }

    /// Leaves the finger that is down alone from now on. Something in the page that takes it for
    /// itself can also keep its `touchmove` from getting here.
    pub fn give_up(self) {
        if self.has_touch() {
            self.spring_back(0.);
        }
        self.touch.set_value(Touch::NotOurs);
    }

    pub fn began(self, event: &TouchEvent) {
        self.give_up();
        if let Some((x, y)) = only_finger(event) {
            self.touch.set_value(Touch::Undecided { x, y });
        }
    }

    /// Its listener must not be passive. One on an element isn't, unless it says so.
    pub fn moved(self, event: &TouchEvent) {
        let Some((x, y)) = only_finger(event) else {
            return;
        };
        match self.touch.get_value() {
            Touch::NotOurs => {}
            Touch::Undecided {
                x: from_x,
                y: from_y,
            } => {
                let (across, down) = (x - from_x, y - from_y);
                if across.abs().max(down.abs()) < DECIDES_AT {
                    return;
                }
                let is_pull = down > across.abs() && event.cancelable() && self.may_pull(event);
                if is_pull && let Some(page) = self.page.get_untracked() {
                    event.prevent_default();
                    let mut pull = Pull {
                        from: y - stop(&page),
                        height: page.offset_height().into(),
                        path: Vec::new(),
                    };
                    pull.follow(y, event.time_stamp());
                    self.touch.set_value(Touch::Pull(pull));
                } else {
                    self.touch.set_value(Touch::NotOurs);
                }
            }
            Touch::Pull(mut pull) => {
                // Once is enough on an iPhone, which then calls the rest not cancelable.
                if event.cancelable() {
                    event.prevent_default();
                }
                pull.follow(y, event.time_stamp());
                if let Some(page) = self.page.get_untracked() {
                    place(&page, pull.offset());
                }
                self.touch.set_value(Touch::Pull(pull));
            }
        }
    }

    pub fn ended(self, event: &TouchEvent) {
        if let Touch::Pull(pull) = self.touch.get_value() {
            let speed = pull.speed(event.time_stamp());
            if pull.leaves(speed) {
                self.leave(speed);
            } else {
                self.spring_back(speed);
            }
        }
        self.touch.set_value(Touch::NotOurs);
    }

    /// The other way to close the page: one tap. What it was opened from is a page of the same
    /// frame, if it is one, and then only what is inside changes.
    pub fn close(self) {
        if self.pages.lies_over_home() {
            self.leave(0.);
        } else {
            self.leave_field();
            self.pages.close();
        }
    }

    /// Not where the finger scrolls something, or moves the cursor in what is written.
    fn may_pull(self, event: &TouchEvent) -> bool {
        let page = self.page.get_untracked();
        let mut at = event.target().and_then(|it| it.dyn_into::<Element>().ok());
        while let Some(element) = at {
            // An iPhone's list is above its top while it bounces.
            if element.scroll_top() > 0 || has_text(&element) {
                return false;
            }
            if page.as_deref().is_some_and(|page| ***page == **element) {
                break;
            }
            at = element.parent_element();
        }
        true
    }

    /// Slides down, at first as fast as the finger did, and then closes everything. Nothing in
    /// the page can be tapped meanwhile.
    fn leave(self, speed: f64) {
        let Some(page) = self.page.get_untracked() else {
            return;
        };
        self.leave_field();
        page.set_inert(true);
        let height = f64::from(page.offset_height());
        let left = (height - stop(&page)).max(1.);
        let lasts = if wants_stillness() {
            0.
        } else {
            let lasts = (left / speed.max(FLICK) / FRAME).floor() * FRAME + FRAME / 2.;
            lasts.clamp(LEAVES_IN_AT_LEAST, SETTLES_IN)
        };
        // A little further than its height, because its shadow is seen too.
        slide(
            &page,
            lasts,
            speed * lasts / left,
            "translateY(calc(100% + 2rem))",
        );
        self.is_leaving.set_value(true);
        let close = move || {
            // Unless it came back, or is gone already.
            if self.is_leaving.try_get_value() == Some(true) {
                self.pages.close_all();
            }
        };
        set_timeout(close, Duration::from_millis(lasts as u64));
    }

    /// What was typed into a field of the settings is saved once the field is left, and a finger
    /// on something else doesn't do that on an iPhone.
    fn leave_field(self) {
        if let Some(page) = self.page.get_untracked()
            && let Some(field) = document().active_element()
            && page.contains(Some(&field))
        {
            _ = field.unchecked_into::<HtmlElement>().blur();
        }
    }

    fn come_back(self) {
        if self.is_leaving.get_value()
            && let Some(page) = self.page.get_untracked()
        {
            self.is_leaving.set_value(false);
            page.set_inert(false);
            self.spring_back(0.);
        }
    }

    fn spring_back(self, speed: f64) {
        if let Some(page) = self.page.get_untracked() {
            let offset = stop(&page).max(1.);
            // At least so fast that it seems to be pulled back.
            let start = (-speed * SETTLES_IN / offset).max(1.5);
            slide(&page, SETTLES_IN, start, "none");
        }
    }
}

/// Where the finger is, if there is just one.
fn only_finger(event: &TouchEvent) -> Option<(f64, f64)> {
    let touches = event.touches();
    let finger = touches.item(0).filter(|_| touches.length() == 1)?;
    Some((finger.client_x().into(), finger.client_y().into()))
}

/// Whether it is a field with text to select. The one for a time has none.
fn has_text(element: &Element) -> bool {
    if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
        return !area.value().is_empty();
    }
    let input = element.dyn_ref::<HtmlInputElement>();
    input.is_some_and(|input| input.type_() == "text" && !input.value().is_empty())
}

/// Stops the page wherever it is by now, and tells how far down that is.
fn stop(page: &HtmlElement) -> f64 {
    let style = window().get_computed_style(page).ok().flatten();
    let transform = style.and_then(|style| style.get_property_value("transform").ok());
    let matrix = DomMatrixReadOnly::new_with_str(&transform.unwrap_or_default());
    let offset = matrix.map_or(0., |matrix| matrix.m42());
    // Its entrance may still be running, and would start again if it were ever switched on.
    set(page, "animation", "none");
    set(page, "transition", "none");
    place(page, offset);
    // Without this, what moves it next would not start from here.
    page.offset_height();
    offset
}

fn place(page: &HtmlElement, offset: f64) {
    set(page, "transform", &format!("translateY({offset}px)"));
}

/// Moves the page by itself. `start` is how fast it begins: 1 is as fast as it is on average.
/// With reduced motion it is there at once (`frontend/style/main.css`).
fn slide(page: &HtmlElement, lasts: f64, start: f64, to: &str) {
    let start = 0.3 * start.clamp(0., 3.3);
    let curve = format!("cubic-bezier(0.3, {start:.3}, 0.5, 1)");
    set(
        page,
        "transition",
        &format!("transform {lasts:.1}ms {curve}"),
    );
    // At rest it has none, so that what is `fixed` in it stays where it belongs.
    set(page, "transform", to);
}

fn set(page: &HtmlElement, property: &str, value: &str) {
    _ = page.style().set_property(property, value);
}
