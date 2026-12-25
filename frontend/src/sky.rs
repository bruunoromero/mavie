//! Shows the sky of the moment, and colours everything by it.

use jiff::Zoned;
use leptos::prelude::*;
use mavie_rules::{Sky, sky};

/// The sky at `time`. The page has its colours before anything is drawn in them.
pub fn follow_sky(time: ReadSignal<Zoned>) -> Memo<Sky> {
    let current = Memo::new(move |_| time.with(sky));
    ImmediateEffect::new_scoped(move || paint(current.get()));
    current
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
