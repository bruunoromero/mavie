//! How pages move, and the home's panel with its picture: only ever by `transform`, straight from
//! the touch or by a transition, so that nothing in them is drawn or laid out again.

use crate::motion::wants_stillness;
use leptos::{
    prelude::*,
    web_sys::{DomMatrixReadOnly, HtmlElement},
};
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

/// In pixels per millisecond. A finger this fast flicks the page away.
pub const FLICK: f64 = 0.5;

/// How long a page takes at the most to settle where a finger let it go, in milliseconds. One that
/// a button moves takes as long as the theme says.
pub const SETTLES_IN: f64 = 300.;
const LEAVES_IN_AT_LEAST: f64 = 120.;
/// So long before a transition would end, it is ended: WebKit was seen to draw one of its first
/// frames again if a frame falls right at the end, and the page flashed. It is there by then, but
/// for a pixel.
const ENDS_BEFORE: f64 = 10.;

/// Tells which of its slides an element is in, if any.
const SLIDE: &str = "data-slide";

#[derive(Clone, Copy, PartialEq)]
pub enum Axis {
    Down,
    Across,
}

impl Axis {
    pub fn of(self, x: f64, y: f64) -> f64 {
        match self {
            Self::Down => y,
            Self::Across => x,
        }
    }

    fn translate(self, length: &str) -> String {
        match self {
            Self::Down => format!("translateY({length})"),
            Self::Across => format!("translateX({length})"),
        }
    }
}

/// Stops `it` wherever it is by now, and tells how far from its place that is.
pub fn stop(it: &HtmlElement, axis: Axis) -> f64 {
    let style = window().get_computed_style(it).ok().flatten();
    let transform = style.and_then(|style| style.get_property_value("transform").ok());
    let matrix = DomMatrixReadOnly::new_with_str(&transform.unwrap_or_default());
    let offset = matrix.map_or(0., |matrix| axis.of(matrix.m41(), matrix.m42()));
    // Its entrance may still be running, and would start again if it were ever switched on.
    set(it, "animation", "none");
    start_at(it, axis, offset);
    offset
}

/// Puts `it` where what moves it next starts from.
pub fn start_at(it: &HtmlElement, axis: Axis, offset: f64) {
    _ = it.remove_attribute(SLIDE);
    set(it, "transition", "none");
    place(it, axis, offset);
    // Without this, only the last of two places would count.
    it.offset_height();
}

/// Puts `it` somewhere at once, after it was stopped.
pub fn place(it: &HtmlElement, axis: Axis, offset: f64) {
    set(it, "transform", &axis.translate(&format!("{offset}px")));
}

/// Puts `it` in its place at once, whatever still moves it.
pub fn rest(it: &HtmlElement) {
    _ = it.remove_attribute(SLIDE);
    set(it, "transition", "none");
    set(it, "transform", "none");
}

/// Moves `it` by itself, to where `to` says, or to its place. `start` is how fast it begins: 1 is
/// as fast as it is on average. With reduced motion it is there at once.
pub fn slide(it: &HtmlElement, axis: Axis, lasts: f64, start: f64, to: Option<&str>) {
    slide_as_one(vec![it.clone()], axis, lasts, start, to);
}

/// The same for several that must be equally far at any moment.
pub fn slide_as_one(all: Vec<HtmlElement>, axis: Axis, lasts: f64, start: f64, to: Option<&str>) {
    let start = 0.3 * start.clamp(0., 3.3);
    let curve = format!("cubic-bezier(0.3, {start:.3}, 0.5, 1)");
    let transition = format!("transform {lasts:.1}ms {curve}");
    // At rest they have none, so that what is `fixed` in them stays where it belongs.
    let to = to.map_or("none".to_owned(), |to| axis.translate(to));
    if wants_stillness() {
        for it in &all {
            set(it, "transform", &to);
        }
        return;
    }
    static SLIDES: AtomicU32 = AtomicU32::new(0);
    let slide = SLIDES.fetch_add(1, Ordering::Relaxed).to_string();
    for it in &all {
        _ = it.set_attribute(SLIDE, &slide);
    }
    // Unless a finger stopped it already.
    let goes_on = move |it: &&HtmlElement| it.get_attribute(SLIDE).as_ref() == Some(&slide);
    // All that is told to move now sets off together, with the next frame.
    request_animation_frame(move || {
        for it in all.iter().filter(&goes_on) {
            set(it, "transition", &transition);
            set(it, "transform", &to);
        }
        let end = move || {
            for it in all.iter().filter(goes_on) {
                set(it, "transition", "none");
            }
        };
        set_timeout(end, Duration::from_millis((lasts - ENDS_BEFORE) as u64));
    });
}

/// When what slides for so long is there, with the frame that it waited for.
pub fn once_there(lasts: f64) -> Duration {
    let waited = if lasts > 0. { 1000. / 60. } else { 0. };
    Duration::from_millis((lasts + waited) as u64)
}

/// How long a page takes for the way that is left: at first as fast as the finger was, if there
/// was one.
pub fn time_for(left: f64, speed: Option<f64>) -> f64 {
    let Some(speed) = speed else {
        return of_theme("--transition-duration-slide").unwrap_or(SETTLES_IN);
    };
    let lasts = left / speed.max(FLICK);
    lasts.clamp(LEAVES_IN_AT_LEAST, SETTLES_IN)
}

/// A duration in milliseconds. The build may write it in seconds.
fn of_theme(name: &str) -> Option<f64> {
    let style = window().get_computed_style(&document().document_element()?);
    let value = style.ok()??.get_property_value(name).ok()?;
    let value = value.trim();
    match value.strip_suffix("ms") {
        Some(ms) => ms.parse().ok(),
        None => Some(value.strip_suffix('s')?.parse::<f64>().ok()? * 1000.),
    }
}

fn set(it: &HtmlElement, property: &str, value: &str) {
    _ = it.style().set_property(property, value);
}
