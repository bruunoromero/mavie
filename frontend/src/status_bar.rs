//! The strip behind the iPhone's clock. There iOS shows a colour that it takes from the page, by
//! rules of its own (`docs/iphone.md`).

use crate::{places::Place, sky::color_browser_bars};
use leptos::{html, prelude::*};
use mavie_rules::Sky;

/// What is at the upper edge of the screen. Whoever changes that says so here.
#[derive(Clone, Copy)]
pub struct TopEdge {
    /// Where Mavie is on the home.
    pub place: RwSignal<Place>,
    /// Whether the pages over the home are away from the top, so that it is seen above them.
    pub shows_home: RwSignal<bool>,
    /// Whether all that is seen is darker, because something lies over it.
    pub is_dimmed: RwSignal<bool>,
}

impl TopEdge {
    /// Call it once, above everything that uses it.
    pub fn provide() -> Self {
        let edge = Self {
            place: RwSignal::new(Place::default()),
            shows_home: RwSignal::new(false),
            is_dimmed: RwSignal::new(false),
        };
        provide_context(edge);
        edge
    }
}

/// Gives the strip behind the clock the colour of what is right below it. An iPhone that draws the
/// app there gets no strip, but a shade that keeps its white clock readable.
///
/// `is_covered` tells whether a page is over the home.
#[component]
pub fn StatusBar(edge: TopEdge, sky: Memo<Sky>, is_covered: Memo<bool>) -> impl IntoView {
    let color = Memo::new(move |_| {
        if is_covered.get() && !edge.shows_home.get() {
            if edge.is_dimmed.get() {
                "bg-sheet-dimmed"
            } else {
                "bg-sheet"
            }
        } else if edge.place.get().is_outdoors() {
            "bg-sky-top"
        } else {
            "bg-wall"
        }
    });
    view! {
        <div
            data-clock-shade
            class="pointer-events-none fixed inset-x-0 top-0 z-10 h-[calc(1.5*env(safe-area-inset-top))] bg-linear-to-b from-status-bar from-25% to-transparent"
        ></div>
        // A new one for each colour: iOS may keep the colour of one that only changes.
        <For
            each=move || [(sky.get(), color.get())]
            key=|(sky, color)| format!("{sky:?} {color}")
            let:((_, color))
        >
            <Strip color />
        </For>
    }
}

/// What iOS takes the colour from. It must be above everything else, more than 10 pixels high and
/// have a colour, but it draws nothing: `bg-clip-text` leaves only what is behind letters.
#[component]
fn Strip(color: &'static str) -> impl IntoView {
    let strip = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(strip) = strip.get() {
            color_browser_bars(&strip);
        }
    });
    view! {
        <div
            node_ref=strip
            data-behind-clock
            aria-hidden="true"
            class=format!("pointer-events-none fixed inset-x-0 top-0 z-30 h-3 bg-clip-text {color}")
        ></div>
    }
}
