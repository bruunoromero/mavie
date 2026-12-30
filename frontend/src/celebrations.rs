//! Plays the celebration of a check-in, once, and ends it at the first tap.

use crate::motion::wants_stillness;
use leptos::{ev, prelude::*};
use mavie_rules::Celebration;
use std::time::Duration;

/// How long all of it takes, Mavie and what flies around them.
const LASTS: Duration = Duration::from_millis(1600);
/// With reduced motion nothing plays, but a second tap on the check-in may still be coming.
const SETTLES: Duration = Duration::from_millis(700);

#[derive(Clone, Copy)]
pub struct Celebrations {
    /// Whether a page lies over the scene.
    is_covered: Memo<bool>,
    pub playing: ReadSignal<Option<Celebration>>,
    set_playing: WriteSignal<Option<Celebration>>,
    /// Whether one plays or, with reduced motion, would have just begun.
    is_on: StoredValue<bool>,
    ending: StoredValue<Option<TimeoutHandle>>,
    /// Whether the finger that ended one may still be down, or has just been lifted.
    ended_by_touch: StoredValue<bool>,
}

impl Celebrations {
    /// Plays what comes up in `next`, and takes it out. It waits for as long as `is_finishing`,
    /// when what covers the scene is about to go by itself.
    pub fn new(
        next: RwSignal<Option<Celebration>>,
        is_covered: Memo<bool>,
        is_finishing: Memo<bool>,
    ) -> Self {
        let (playing, set_playing) = signal(None);
        let celebrations = Self {
            is_covered,
            playing,
            set_playing,
            is_on: StoredValue::new(false),
            ending: StoredValue::new(None),
            ended_by_touch: StoredValue::new(false),
        };
        Effect::new(move |_| {
            if let Some(celebration) = next.get().filter(|_| !is_finishing.get()) {
                next.set(None);
                celebrations.play(celebration);
            }
        });
        // Whoever left doesn't come back for the rest of it.
        Effect::new(move |_| {
            if is_covered.get() {
                celebrations.end();
            }
        });
        let left = window_event_listener(ev::visibilitychange, move |_| celebrations.end());
        on_cleanup(move || {
            left.remove();
            celebrations.end();
        });
        celebrations
    }

    /// Unseen or with reduced motion, there is only the happy screen.
    fn play(self, celebration: Celebration) {
        self.end();
        if self.is_covered.get_untracked() || document().hidden() {
            return;
        }
        let lasts = if wants_stillness() {
            SETTLES
        } else {
            self.set_playing.set(Some(celebration));
            LASTS
        };
        self.is_on.set_value(true);
        let ending = set_timeout_with_handle(move || self.end(), lasts).ok();
        self.ending.set_value(ending);
    }

    fn end(self) {
        if let Some(ending) = self.ending.try_update_value(Option::take).flatten() {
            ending.clear();
        }
        self.is_on.set_value(false);
        if self.playing.with_untracked(Option::is_some) {
            self.set_playing.set(None);
        }
    }

    /// For every finger that comes down, before anything else hears of it.
    pub fn touched(self) {
        self.ended_by_touch.set_value(self.is_on.get_value());
        self.end();
    }

    /// For every tap, before anything else hears of it. One that ends a celebration does
    /// nothing else: it is often a second tap on the check-in, where the undo is by now.
    pub fn tapped(self, tap: &ev::MouseEvent) {
        let ended_by_touch = self.ended_by_touch.try_update_value(std::mem::take);
        // The finger may have come down before it began, and a keyboard has none.
        if self.is_on.get_value() || ended_by_touch == Some(true) {
            self.end();
            tap.stop_propagation();
            tap.prevent_default();
        }
    }
}

/// What flies around Mavie. Goes over a scene, and may leave it. Places are on the scene's
/// square of 400, like everything else there; `cqmax` is what makes it as large as `Layer`.
#[component]
pub fn Shower(celebration: Celebration) -> impl IntoView {
    let shower = match celebration {
        Celebration::Leaves => (0..34).map(leaf).collect_view().into_any(),
        Celebration::Fireflies => (0..26).map(firefly).collect_view().into_any(),
        Celebration::Birds => (0..11).map(bird).collect_view().into_any(),
        Celebration::Dance | Celebration::Somersault => ().into_any(),
    };
    view! {
        <div
            data-celebration=""
            class="pointer-events-none @container-size absolute inset-0 z-10"
            aria-hidden="true"
        >
            {shower}
        </div>
    }
}

/// Scattered up to `range`, but always the same.
fn scattered(i: u32, range: u32) -> f64 {
    f64::from(i * 53 % range)
}

/// A burst from Mavie's head in every direction, that falls a little.
fn leaf(i: u32) -> impl IntoView {
    let colour = [
        "bg-leaf-red",
        "bg-leaf-yellow",
        "bg-leaf-pale",
        "bg-leaf-green",
    ][i as usize % 4];
    let angle = f64::from(i) * 2.4;
    let x = angle.cos() * (90. + scattered(i, 130));
    let y = angle.sin() * (80. + scattered(i, 150)) + 60.;
    let turn = i * 70;
    view! {
        <i
            class=format!(
                "absolute bottom-[50cqmax] left-1/2 -ml-2 size-3.75 animate-fly rounded-full rounded-tr-none {colour}",
            )
            style=format!("--fly-x:{x:.0}px;--fly-y:{y:.0}px;--fly-turn:{turn}deg")
        ></i>
    }
}

/// They light up all over the hill and rise.
fn firefly(i: u32) -> impl IntoView {
    let left = i * 37 % 96;
    let top = 30. + scattered(i, 58);
    let x = if i.is_multiple_of(2) { -26 } else { 26 };
    let delay = i % 7 * 60;
    view! {
        <i
            class="absolute size-2.25 animate-glow rounded-full bg-firefly shadow-firefly"
            style=format!("left:{left}%;top:{top}%;--fly-x:{x}px;animation-delay:{delay}ms")
        ></i>
    }
}

/// A flock that Mavie startles.
fn bird(i: u32) -> impl IntoView {
    let x = (f64::from(i) - 5.) * 46.;
    let y = -60. - scattered(i, 110);
    let delay = i % 4 * 60;
    view! {
        <svg
            class="absolute bottom-[54cqmax] left-1/2 -ml-4.5 w-9 animate-fly fill-none stroke-on-sky"
            style=format!("--fly-x:{x}px;--fly-y:{y}px;animation-delay:{delay}ms")
            viewBox="-20 -12 40 24"
        >
            <path
                class="animate-flap"
                d="M-17 -5Q-8 -10 0 3Q8 -10 17 -5"
                stroke-width="5"
                stroke-linecap="round"
            />
        </svg>
    }
}
