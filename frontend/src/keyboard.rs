//! The phone's keyboard, which lies over the app: an iPhone makes nothing smaller for it.

use crate::input::TEXT_FIELDS;
use leptos::{
    ev,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
};
use std::time::Duration;

/// How long the tap that takes the focus away needs to be over.
const TAP_LASTS: Duration = Duration::from_millis(100);

/// What a keyboard covers, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Covered {
    /// How far the phone has pushed the app up, so that its upper edge is out of sight.
    pub above: f64,
    pub below: f64,
}

/// What is out of sight while the owner types in a field, for as long as the caller lives.
pub fn covered_by_keyboard() -> ReadSignal<Covered> {
    let (covered, set_covered) = signal(Covered::default());
    let look = move || {
        let field = document().active_element();
        let is_typing = field.is_some_and(|it| it.matches(TEXT_FIELDS).unwrap_or(false));
        // Only while typing, because some versions of iOS forget to say that all is free again.
        let seen = window().visual_viewport().filter(|_| is_typing);
        let now = seen.zip(document().document_element()).map(|(seen, app)| {
            let above = seen.offset_top().max(0.);
            let below = f64::from(app.client_height()) - above - seen.height();
            Covered {
                above,
                below: below.max(0.),
            }
        });
        let now = now.unwrap_or_default();
        if set_covered.try_update_untracked(|it| *it != now) == Some(true) {
            set_covered.set(now);
        }
    };
    // Not at once: what the finger is on must not move away before its tap counts.
    let left = window_event_listener(ev::focusout, move |_| set_timeout(look, TAP_LASTS));
    let look = Closure::<dyn Fn()>::new(look);
    if let Some(seen) = window().visual_viewport() {
        let look = look.as_ref().unchecked_ref();
        _ = seen.add_event_listener_with_callback("resize", look);
        _ = seen.add_event_listener_with_callback("scroll", look);
    }
    let look = StoredValue::new_local(look);
    on_cleanup(move || {
        left.remove();
        if let Some(seen) = window().visual_viewport() {
            look.with_value(|look| {
                let look = look.as_ref().unchecked_ref();
                _ = seen.remove_event_listener_with_callback("resize", look);
                _ = seen.remove_event_listener_with_callback("scroll", look);
            });
        }
    });
    covered
}
