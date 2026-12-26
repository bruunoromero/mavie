//! The picture: the sky of the moment over the hill where Mavie lives, or another place.

use crate::{
    celebrations::Shower,
    flowers::Flowers,
    mavie::Mavie,
    motion::Pose,
    places::{Gym, Mat, Place, Room, Trail},
};
use leptos::prelude::*;
use mavie_rules::{Celebration, Sky};

/// Fills what the sheet below leaves free. `flowers` are those of `Screen::flowers`, or none
/// while they are not known, or in a picture that isn't the home's. `celebration` is the one
/// that is playing. Mavie rests while a page covers them. `children` lie over the picture,
/// such as icons.
#[component]
pub fn Scene(
    #[prop(into)] sky: Signal<Sky>,
    #[prop(into)] pose: Signal<Pose>,
    #[prop(optional, into)] place: Signal<Place>,
    #[prop(optional, into)] flowers: Signal<Vec<bool>>,
    #[prop(optional, into)] celebration: Signal<Option<Celebration>>,
    #[prop(optional, into)] is_covered: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let place = Memo::new(move |_| place.get());
    let surroundings = move || match place.get() {
        Place::Hill => view! {
            <Hill />
            <Flowers flowers />
        }
        .into_any(),
        Place::Room => view! { <Room sky /> }.into_any(),
        Place::Gym => view! { <Gym sky /> }.into_any(),
        Place::Trail => view! { <Trail /> }.into_any(),
        Place::Mat => view! { <Mat sky /> }.into_any(),
    };
    let has_shoes = Signal::derive(move || place.get().has_shoes());
    let x = Signal::derive(move || place.get().of_mavie().0);
    let y = Signal::derive(move || place.get().of_mavie().1);
    view! {
        <div class="relative shrink-0 grow basis-52.5 bg-linear-to-b/srgb from-sky-top to-sky-low">
            <svg class="absolute inset-0 size-full" aria-hidden="true">
                <Show when=move || place.get().is_outdoors()>
                    {move || view! { <Heavens sky=sky.get() /> }}
                </Show>
                <Layer>
                    {surroundings}
                    // The same Mavie in every place, so that they only move.
                    <Mavie pose celebration is_covered has_shoes x y size=176. />
                </Layer>
            </svg>
            {children.map(|children| children())}
            {move || celebration.get().map(|celebration| view! { <Shower celebration /> })}
        </div>
    }
}

/// The scene as a small picture, on a page that has little else to show. Its edges are cut
/// off, so that Mavie isn't too small in it.
#[component]
pub fn Vignette(#[prop(into)] sky: Signal<Sky>, #[prop(into)] pose: Signal<Pose>) -> impl IntoView {
    view! {
        <div class="mb-4 flex h-55 shrink-0 flex-col overflow-clip rounded-card">
            <div class="-mx-8 -mb-10 flex grow flex-col">
                <Scene sky pose />
            </div>
        </div>
    }
}

/// A drawing on a square of 400 that covers the scene and stands on its lower edge. What
/// sticks out is cut off, at both sides unless `x` says `xMin` or `xMax`.
#[component]
fn Layer(#[prop(default = "xMid")] x: &'static str, children: Children) -> impl IntoView {
    view! {
        <svg
            width="100%"
            height="100%"
            viewBox="0 0 400 400"
            preserveAspectRatio=format!("{x}YMax slice")
        >
            {children()}
        </svg>
    }
}

#[component]
fn Heavens(sky: Sky) -> impl IntoView {
    // Sun and moon keep to the side they are on, so that a tall screen doesn't cut them.
    let sun = |side, x: u32, y: u32| {
        view! {
            <Layer x=side>
                <circle class="fill-sun" cx=x cy=y r="42" />
            </Layer>
            <Layer>
                <Clouds />
            </Layer>
        }
        .into_any()
    };
    match sky {
        Sky::Morning => sun("xMin", 55, 175),
        Sky::Afternoon => sun("xMin", 62, 82),
        Sky::Sunset => sun("xMax", 345, 185),
        Sky::Night => view! {
            <Layer x="xMin">
                <Stars />
                <path class="fill-sun" d="M63.5 45A42 42 0 1 0 98.4 107.9A36 36 0 0 1 63.5 45z" />
            </Layer>
        }
        .into_any(),
    }
}

#[component]
fn Stars() -> impl IntoView {
    // Scattered, but the same every night, and none in front of the moon.
    let star = |i: i32| {
        let (x, y) = (i * i * 37 % 397, i * i * i * 11 % 210);
        let is_free = (x - 62).pow(2) + (y - 87).pow(2) > 50 * 50;
        is_free.then(|| view! { <circle cx=x cy=y r=1. + f64::from(i % 3) * 0.6 /> })
    };
    view! {
        <g class="fill-cloud" opacity=".8">
            {(0..30).filter_map(star).collect_view()}
        </g>
    }
}

#[component]
fn Clouds() -> impl IntoView {
    view! {
        <g class="fill-cloud" opacity=".75">
            <path d="M250 90a18 18 0 0 1 34 -8a15 15 0 0 1 26 8a12 12 0 0 1 4 24h-62a13 13 0 0 1 -2 -24z" />
            <path d="M20 130a12 12 0 0 1 23 -6a11 11 0 0 1 19 7a8 8 0 0 1 0 16h-42a9 9 0 0 1 0 -17z" />
        </g>
    }
}

#[component]
fn Hill() -> impl IntoView {
    view! {
        <path class="fill-hill-far" d="M0 260Q90 170 200 245T400 215V400H0z" />
        <path class="fill-hill-mid" d="M0 300Q120 225 250 290T400 270V400H0z" />
        <path class="fill-hill-near" d="M0 345Q200 275 400 340V400H0z" />
    }
}
