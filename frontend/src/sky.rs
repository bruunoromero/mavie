//! Shows the sky of the moment, and colours everything by it.

use jiff::Zoned;
use leptos::{prelude::*, web_sys::Element};
use mavie_rules::{Sky, sky};

/// The sky at `time`. The page has its colours before anything is drawn in them.
pub fn follow_sky(time: ReadSignal<Zoned>) -> Memo<Sky> {
    let current = Memo::new(move |_| time.with(sky));
    ImmediateEffect::new_scoped(move || paint(current.get()));
    current
}

/// Picks the colours in style/theme.css.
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
}

/// Gives the browser's own bars the background colour of `it`.
pub fn color_browser_bars(it: &Element) {
    let style = window().get_computed_style(it).ok().flatten();
    let color = style.and_then(|style| style.get_property_value("background-color").ok());
    let bars = document().query_selector("meta[name=theme-color]");
    if let (Some(color), Ok(Some(bars))) = (color, bars) {
        _ = bars.set_attribute("content", &color);
    }
}
