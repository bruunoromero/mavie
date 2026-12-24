//! Keeps the sky right for as long as the app is open, and colours everything by it.

use crate::clock::now;
use leptos::{ev, prelude::*};
use mavie_rules::{Sky, next_sky, sky};
use std::time::Duration;

/// Call it once: it keeps watching for as long as the page lives.
pub fn watch_sky() -> ReadSignal<Sky> {
    let (current, set_current) = signal(sky(&now()));
    let timer = StoredValue::new(None::<TimeoutHandle>);
    look_up(set_current, timer);
    // The phone slept through the timer, or is in another time zone by now.
    _ = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
            look_up(set_current, timer);
        }
    });
    current
}

/// Shows the sky of this moment, and looks again when the next one begins.
fn look_up(current: WriteSignal<Sky>, timer: StoredValue<Option<TimeoutHandle>>) {
    let now = now();
    let sky = sky(&now);
    paint(sky);
    current.set(sky);

    let wait = next_sky(&now).duration_since(now.timestamp());
    let wait = Duration::try_from(wait).unwrap_or_default();
    let next = set_timeout_with_handle(move || look_up(current, timer), wait).ok();
    if let Some(previous) = timer.try_update_value(|timer| std::mem::replace(timer, next)) {
        previous.inspect(TimeoutHandle::clear);
    }
}

/// Picks the colours in style/theme.css, and gives the browser's own bars the one that the
/// picture has at its top.
fn paint(sky: Sky) {
    let Some(root) = document().document_element() else {
        return;
    };
    let name = match sky {
        Sky::Morning => "morning",
        Sky::Afternoon => "afternoon",
        Sky::Sunset => "sunset",
        Sky::Night => "night",
    };
    _ = root.set_attribute("data-sky", name);

    let top = window()
        .get_computed_style(&root)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value("--color-sky-top").ok());
    let bars = document().query_selector("meta[name=theme-color]");
    if let (Some(top), Ok(Some(bars))) = (top, bars) {
        _ = bars.set_attribute("content", &top);
    }
}
