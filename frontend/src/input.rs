//! Input modality (keyboard vs touch/pointer) and native-app zoom prevention.
//!
//! - Focus rings only draw while navigating with a keyboard (`html[data-keyboard]`): on iOS
//!   WebKit, programmatic focus (such as opening a note menu from a long-press timer or a sheet
//!   from a `<textarea>`) can otherwise trigger `:focus-visible` during pure touch use.
//! - Pinch-zoom and double-tap-to-zoom are disabled across the app so it behaves like a native iOS
//!   app (Mavie scales all typography in `rem` with the owner's system text size instead).

use leptos::{
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
    web_sys::{AddEventListenerOptions, Element, Event, KeyboardEvent, TouchEvent},
};
use std::{cell::Cell, rc::Rc};

/// Max interval between two taps that iOS treats as a double tap, in milliseconds.
const DOUBLE_TAP_MS: f64 = 350.;
/// Max drift during a single tap before it counts as a scroll or drag, in pixels.
const TAP_DRIFT_PX: f64 = 10.;
/// Two taps on a button that goes on to the next thing are one if they are this close.
const SAME_TAP_MS: f64 = 400.;

/// Max distance between two taps for them to count as a double tap, in pixels.
const DOUBLE_TAP_PX: f64 = 44.;

/// Fields where typing on the virtual keyboard must not turn on button focus rings.
pub const TEXT_FIELDS: &str = "textarea, input:not([type='button']):not([type='submit']):not([type='checkbox']):not([type='radio'])";
/// Controls where rapid taps or double-tap word selection belong to the control, never zoom.
const INTERACTIVE_OR_EDITABLE: &str = "button, a, input, textarea, select, label";

/// Watches keyboard vs pointer input and blocks pinch-zoom and double-tap-zoom for the life of the
/// app. Call once in [`Root`](crate::app::App).
pub fn watch_input() {
    let keydown = Closure::<dyn Fn(KeyboardEvent)>::new(on_keydown);
    let pointer = Closure::<dyn Fn(Event)>::new(|_| set_keyboard(false));
    let capture = AddEventListenerOptions::new();
    capture.set_capture(true);
    let win = window();
    _ = win.add_event_listener_with_callback_and_add_event_listener_options(
        "keydown",
        keydown.as_ref().unchecked_ref(),
        &capture,
    );
    _ = win.add_event_listener_with_callback_and_add_event_listener_options(
        "pointerdown",
        pointer.as_ref().unchecked_ref(),
        &capture,
    );
    _ = win.add_event_listener_with_callback_and_add_event_listener_options(
        "touchstart",
        pointer.as_ref().unchecked_ref(),
        &capture,
    );

    let active = AddEventListenerOptions::new();
    active.set_passive(false);
    let doc = document();

    // iOS Safari / WKWebView fires proprietary gesture events for pinch-to-zoom.
    let gesture = Closure::<dyn Fn(Event)>::new(|event: Event| {
        if event.cancelable() {
            event.prevent_default();
        }
    });
    for name in ["gesturestart", "gesturechange"] {
        _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
            name,
            gesture.as_ref().unchecked_ref(),
            &active,
        );
    }

    let started = Rc::new(Cell::new(None::<(f64, f64)>));
    let last_tap = Rc::new(Cell::new(None::<(f64, f64, f64)>));

    let touchstart = {
        let started = Rc::clone(&started);
        let last_tap = Rc::clone(&last_tap);
        Closure::<dyn Fn(TouchEvent)>::new(move |event: TouchEvent| {
            let touches = event.touches();
            if touches.length() > 1 {
                started.set(None);
                last_tap.set(None);
                if event.cancelable() {
                    event.prevent_default();
                }
            } else if let Some(touch) = touches.item(0) {
                started.set(Some((
                    f64::from(touch.client_x()),
                    f64::from(touch.client_y()),
                )));
            }
        })
    };
    let touchmove = {
        let started = Rc::clone(&started);
        let last_tap = Rc::clone(&last_tap);
        Closure::<dyn Fn(TouchEvent)>::new(move |event: TouchEvent| {
            let touches = event.touches();
            if touches.length() > 1 {
                started.set(None);
                last_tap.set(None);
                if event.cancelable() {
                    event.prevent_default();
                }
            } else if let Some((sx, sy)) = started.get()
                && let Some(touch) = touches.item(0)
            {
                let dx = f64::from(touch.client_x()) - sx;
                let dy = f64::from(touch.client_y()) - sy;
                if dx.hypot(dy) > TAP_DRIFT_PX {
                    started.set(None);
                }
            }
        })
    };
    let touchend = {
        let started = Rc::clone(&started);
        let last_tap = Rc::clone(&last_tap);
        Closure::<dyn Fn(TouchEvent)>::new(move |event: TouchEvent| {
            if event.touches().length() > 0 {
                return;
            }
            let Some((x, y)) = started.take() else {
                return;
            };
            if is_inside(&event, INTERACTIVE_OR_EDITABLE) {
                last_tap.set(None);
                return;
            }
            let now = event.time_stamp();
            let is_double = last_tap.get().is_some_and(|(prev_at, prev_x, prev_y)| {
                let dt = now - prev_at;
                (0.0..=DOUBLE_TAP_MS).contains(&dt)
                    && (x - prev_x).hypot(y - prev_y) <= DOUBLE_TAP_PX
            });
            last_tap.set(Some((now, x, y)));
            if is_double && event.cancelable() {
                event.prevent_default();
            }
        })
    };
    let touchcancel = Closure::<dyn Fn(TouchEvent)>::new(move |_| {
        started.set(None);
    });

    _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
        "touchstart",
        touchstart.as_ref().unchecked_ref(),
        &active,
    );
    _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
        "touchmove",
        touchmove.as_ref().unchecked_ref(),
        &active,
    );
    _ = doc.add_event_listener_with_callback_and_add_event_listener_options(
        "touchend",
        touchend.as_ref().unchecked_ref(),
        &active,
    );
    _ = doc.add_event_listener_with_callback("touchcancel", touchcancel.as_ref().unchecked_ref());

    let keep = StoredValue::new_local((
        keydown,
        pointer,
        gesture,
        touchstart,
        touchmove,
        touchend,
        touchcancel,
    ));
    on_cleanup(move || {
        keep.with_value(
            |(keydown, pointer, gesture, touchstart, touchmove, touchend, touchcancel)| {
                let win = window();
                _ = win.remove_event_listener_with_callback_and_bool(
                    "keydown",
                    keydown.as_ref().unchecked_ref(),
                    true,
                );
                _ = win.remove_event_listener_with_callback_and_bool(
                    "pointerdown",
                    pointer.as_ref().unchecked_ref(),
                    true,
                );
                _ = win.remove_event_listener_with_callback_and_bool(
                    "touchstart",
                    pointer.as_ref().unchecked_ref(),
                    true,
                );
                let doc = document();
                for name in ["gesturestart", "gesturechange"] {
                    _ = doc.remove_event_listener_with_callback(
                        name,
                        gesture.as_ref().unchecked_ref(),
                    );
                }
                _ = doc.remove_event_listener_with_callback(
                    "touchstart",
                    touchstart.as_ref().unchecked_ref(),
                );
                _ = doc.remove_event_listener_with_callback(
                    "touchmove",
                    touchmove.as_ref().unchecked_ref(),
                );
                _ = doc.remove_event_listener_with_callback(
                    "touchend",
                    touchend.as_ref().unchecked_ref(),
                );
                _ = doc.remove_event_listener_with_callback(
                    "touchcancel",
                    touchcancel.as_ref().unchecked_ref(),
                );
            },
        );
    });
}

fn on_keydown(event: KeyboardEvent) {
    if event.meta_key() || event.ctrl_key() || event.alt_key() {
        return;
    }
    let key = event.key();
    let is_nav = matches!(
        key.as_str(),
        "Tab"
            | "ArrowDown"
            | "ArrowUp"
            | "ArrowLeft"
            | "ArrowRight"
            | "Home"
            | "End"
            | "Escape"
            | "Enter"
            | " "
    );
    if key == "Tab" || (is_nav && !is_inside(&event, TEXT_FIELDS)) {
        set_keyboard(true);
    }
}

fn set_keyboard(on: bool) {
    if let Some(root) = document().document_element() {
        if on {
            _ = root.set_attribute("data-keyboard", "");
        } else {
            _ = root.remove_attribute("data-keyboard");
        }
    }
}

/// Whether this tap is the second of two quick ones. It would do something to what only came with
/// the first. `last` must outlive what a tap builds anew.
pub fn is_same_tap(last: StoredValue<f64>) -> bool {
    let tapped = js_sys::Date::now();
    let last = last.try_update_value(|last| std::mem::replace(last, tapped));
    last.is_some_and(|last| (tapped - last).abs() < SAME_TAP_MS)
}

fn is_inside(event: &Event, selector: &str) -> bool {
    event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .is_some_and(|element| element.closest(selector).ok().flatten().is_some())
}
