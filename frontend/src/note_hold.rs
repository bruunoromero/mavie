//! Holding a note. iPhones don't tell a page about a held finger, so [`Hold`] times it. Its touch
//! goes on after the hold was told, and must then neither tap something nor move the page.

use crate::page_gestures::PageGestures;
use leptos::{
    ev,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::{Element, Event, MouseEvent, PointerEvent, TouchEvent},
};
use std::time::Duration;

/// As long as on an iPhone.
const HOLD: Duration = Duration::from_millis(500);
/// A finger never keeps quite still.
const MOVES_BY: f64 = 10.;
/// A finger that comes this soon after the list moved, in ms, only stops it.
const STILL_MOVES: f64 = 100.;
/// By then the browser has made a click out of the finger that held, if it does.
const CLICKS_WITHIN: Duration = Duration::from_millis(400);

/// The finger on a list of cards. `T` tells them apart.
#[derive(Clone, Copy)]
pub struct Hold<T: Copy + PartialEq + Send + Sync + 'static> {
    /// The card under a finger that may become a hold.
    card: RwSignal<Option<T>>,
    press: StoredValue<Option<Press>>,
    /// Whether the finger that held may still be down, or its click still to come.
    is_ending: StoredValue<bool>,
    scrolled_at: StoredValue<f64>,
    gestures: PageGestures,
}

struct Press {
    from: (f64, f64),
    /// Before the card was lifted.
    place: Place,
    timer: Option<TimeoutHandle>,
    on_hold: Callback<Place>,
}

/// Where a card is on the screen.
#[derive(Clone, Copy, PartialEq)]
pub struct Place {
    pub top: f64,
    pub left: f64,
    pub width: f64,
}

impl Place {
    pub fn of(card: &Element) -> Self {
        let place = card.get_bounding_client_rect();
        Self {
            top: place.top(),
            left: place.left(),
            width: place.width(),
        }
    }
}

impl<T: Copy + PartialEq + Send + Sync + 'static> Hold<T> {
    /// Call it once in the list, whose life it shares.
    pub fn new() -> Self {
        let hold = Self {
            card: RwSignal::new(None),
            press: StoredValue::new(None),
            is_ending: StoredValue::new(false),
            scrolled_at: StoredValue::new(f64::NEG_INFINITY),
            gestures: expect_context(),
        };
        // On the window, because the card may be drawn anew under the finger.
        let listeners = [
            // A second finger, wherever it is.
            window_event_listener(ev::pointerdown, move |event| {
                if !event.is_primary() {
                    hold.let_go();
                }
            }),
            window_event_listener(ev::pointermove, move |event| hold.moved(&event)),
            window_event_listener(ev::pointerup, move |_| hold.released()),
            // Also when the browser takes the finger for scrolling.
            window_event_listener(ev::pointercancel, move |_| hold.released()),
        ];
        let hidden = window_event_listener(ev::visibilitychange, move |_| hold.let_go());
        // It doesn't bubble.
        let scrolled = Closure::<dyn Fn(Event)>::new(move |event: Event| {
            hold.scrolled_at.set_value(event.time_stamp());
            hold.let_go();
        });
        _ = document().add_event_listener_with_callback_and_bool(
            "scroll",
            scrolled.as_ref().unchecked_ref(),
            true,
        );
        let scrolled = StoredValue::new_local(scrolled);
        on_cleanup(move || {
            for listener in listeners {
                listener.remove();
            }
            hidden.remove();
            scrolled.with_value(|scrolled| {
                _ = document().remove_event_listener_with_callback_and_bool(
                    "scroll",
                    scrolled.as_ref().unchecked_ref(),
                    true,
                );
            });
            hold.let_go();
        });
        hold
    }

    /// Whether the card is under a finger that may become a hold.
    pub fn may_be_on(self, card: T) -> bool {
        self.card.get() == Some(card)
    }

    /// Call it for a finger that comes down on `card`. `on_hold` gets where that is.
    pub fn press(
        self,
        event: &PointerEvent,
        card: T,
        on_hold: impl Fn(Place) + Send + Sync + 'static,
    ) {
        self.let_go();
        let is_plain = event.is_primary() && event.button() == 0;
        let is_still = event.time_stamp() - self.scrolled_at.get_value() > STILL_MOVES;
        let Some(element) = card_of(event).filter(|_| is_plain && is_still) else {
            return;
        };
        let timer = set_timeout_with_handle(move || _ = self.finish(), HOLD);
        self.press.set_value(Some(Press {
            from: (event.client_x().into(), event.client_y().into()),
            place: Place::of(&element),
            timer: timer.ok(),
            on_hold: Callback::new(on_hold),
        }));
        self.card.set(Some(card));
    }

    /// The finger that is down, if any, was there for long enough. Tells whether there was one.
    pub fn finish(self) -> bool {
        let press = self.press.with_value(|press| {
            let press = press.as_ref()?;
            Some((press.place, press.on_hold))
        });
        let Some((place, on_hold)) = press else {
            return false;
        };
        // The page may be under way with this finger before it moved too far for a hold.
        if !self.gestures.has_touch() {
            self.is_ending.set_value(true);
            on_hold.run(place);
        }
        self.let_go();
        true
    }

    fn moved(self, event: &PointerEvent) {
        let is_away = self.press.with_value(|press| {
            press.as_ref().is_some_and(|Press { from: (x, y), .. }| {
                let across = f64::from(event.client_x()) - x;
                let down = f64::from(event.client_y()) - y;
                across.hypot(down) > MOVES_BY
            })
        });
        if is_away {
            self.let_go();
        }
    }

    fn released(self) {
        self.let_go();
        if self.is_ending.get_value() {
            // The list may be gone by then.
            let end = move || _ = self.is_ending.try_set_value(false);
            set_timeout(end, CLICKS_WITHIN);
        }
    }

    /// The finger is no hold, or no longer one.
    pub fn let_go(self) {
        let press = self.press.try_update_value(Option::take).flatten();
        if let Some(press) = press {
            if let Some(timer) = press.timer {
                timer.clear();
            }
            self.card.set(None);
        }
    }

    /// Call it for every move of a finger on the list, so that one that held neither scrolls the
    /// list nor moves the page.
    pub fn keep_still(self, event: &TouchEvent) {
        if self.is_ending.get_value() {
            event.stop_propagation();
            if event.cancelable() {
                event.prevent_default();
            }
        }
    }

    /// Call it for every finger that leaves the list, so that one that held taps nothing. The
    /// page is still told that it left.
    pub fn end_touch(self, event: &TouchEvent) {
        if self.is_ending.get_value() && event.cancelable() {
            event.prevent_default();
        }
    }

    /// Call it first for every click on what the hold opened, so that the finger that held
    /// chooses nothing there. A key or VoiceOver makes a click without a finger, which is always
    /// meant.
    pub fn stop_click(self, event: &MouseEvent) {
        if self.is_ending.get_value() && event.detail() != 0 {
            event.stop_propagation();
        }
    }

    /// The finger that held is done: call it when another one comes down.
    pub fn forget(self) {
        self.is_ending.set_value(false);
    }
}

/// The card that `event` is about, unless it is about one of its buttons.
pub fn card_of(event: &Event) -> Option<Element> {
    let on = event.target()?.dyn_into::<Element>().ok()?;
    let is_button = on.closest("button").ok()?.is_some();
    let card = event.current_target()?.dyn_into().ok()?;
    (!is_button).then_some(card)
}
