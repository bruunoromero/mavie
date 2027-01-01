//! The picture: the sky of the moment over the hill where Mavie lives, or another place.

use crate::{
    celebrations::Shower,
    flowers::Flowers,
    mavie::Mavie,
    motion::{Pose, wants_stillness},
    page_motion::{once_there, time_for},
    places::{Beach, Gym, Mat, Place, Trail},
};
use leptos::{html, prelude::*};
use mavie_rules::{Celebration, Sky};

/// As high as the home's panel leaves it at its lowest. It is never lower than its frame, which can
/// be higher only once the page scrolls.
const HIGH_AS_ON_HOME: &str = "h-[max(100%,var(--spacing-picture))]";

/// Fills what is below it leaves free. On the home that is a [`Panel`](crate::panel::Panel), which
/// moves `picture` when it needs more room. So the picture keeps its size, and what doesn't fit
/// goes over the upper edge, but never Mavie: before that, the page scrolls. `flowers` are those
/// of `Screen::flowers`, or none while they are not known, or in a picture that isn't the home's.
/// `celebration` is the one that is playing. Mavie rests while a page covers them. `children` lie
/// over the picture and stay in place, such as icons.
#[component]
pub fn Scene(
    #[prop(into)] sky: Signal<Sky>,
    #[prop(into)] pose: Signal<Pose>,
    #[prop(optional, into)] place: Signal<Place>,
    #[prop(optional, into)] flowers: Signal<Vec<bool>>,
    #[prop(optional, into)] celebration: Signal<Option<Celebration>>,
    #[prop(optional, into)] is_covered: Signal<bool>,
    /// What the home's panel moves. Without it the picture is as high as its frame.
    #[prop(optional)]
    picture: Option<NodeRef<html::Div>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let height = if picture.is_some() {
        HIGH_AS_ON_HOME
    } else {
        "h-full"
    };
    let place = Memo::new(move |_| place.get());
    let has_shoes = Signal::derive(move || place.get().has_shoes());
    let has_sunglasses =
        Signal::derive(move || place.get().has_sunglasses() && pose.get() != Pose::Sleeping);
    let at = Signal::derive(move || place.get().of_mavie());
    view! {
        <div class=if picture.is_some() {
            // A banner must keep all of its room, or the panel would cover its buttons.
            "relative min-h-mavie shrink-0 grow basis-52.5 has-data-banner:basis-auto"
        } else {
            "relative shrink-0 grow basis-52.5"
        }>
            // The sky is far away and stays where it is. So its upper edge fits the strip behind
            // the clock (`status_bar.rs`), and neither sun nor cloud moves under the icons.
            <div
                class=format!(
                    "absolute inset-x-0 top-0 bg-linear-to-b/srgb from-sky-top to-sky-low {height}",
                )
                aria-hidden="true"
            >
                <svg class="absolute inset-0 size-full">
                    {move || view! { <Heavens sky=sky.get() /> }}
                </svg>
            </div>
            <div
                node_ref=picture.unwrap_or_default()
                data-picture
                class=format!("absolute inset-x-0 bottom-0 {height}")
                aria-hidden="true"
            >
                <Places place sky flowers />
                <svg class="absolute inset-0 size-full">
                    <Layer>
                        // The same Mavie in every place, so that they only move.
                        <Mavie pose at celebration is_covered has_shoes has_sunglasses size=176. />
                    </Layer>
                </svg>
            </div>
            {picture.map(|_| view! { <UpperEdge place /> })}
            {children.map(|children| children())}
            <div class=format!("pointer-events-none absolute inset-x-0 bottom-0 {height}")>
                {move || celebration.get().map(|celebration| view! { <Shower celebration /> })}
            </div>
        </div>
    }
}

/// Where Mavie is, without the sky. When that changes, the new place fades in while the old one
/// is still there.
#[component]
fn Places(place: Memo<Place>, sky: Signal<Sky>, flowers: Signal<Vec<bool>>) -> impl IntoView {
    // The last one is where they are.
    let seen = RwSignal::new(vec![(0_u32, place.get_untracked())]);
    Effect::new(move |_| {
        let place = place.get();
        let Some(&(last, was)) = seen.read_untracked().last() else {
            return;
        };
        if place == was {
            return;
        }
        let new = last + 1;
        let forget_old = move || {
            _ = seen.try_update(|seen| seen.retain(|(id, _)| *id >= new));
        };
        seen.update(|seen| seen.push((new, place)));
        if wants_stillness() {
            forget_old();
        } else {
            set_timeout(forget_old, once_there(time_for(0., None)));
        }
    });
    let view = move |(id, place): (u32, Place)| {
        // A room covers all that is behind it. In the open, the old place must go by itself.
        let goes = Memo::new(move |_| {
            seen.with(|seen| {
                seen.last()
                    .is_some_and(|(last, new)| *last != id && new.is_outdoors())
            })
        });
        let class = move || {
            if goes.get() {
                "absolute inset-0 size-full animate-vanish"
            } else if id > 0 {
                "absolute inset-0 size-full animate-appear"
            } else {
                "absolute inset-0 size-full"
            }
        };
        let surroundings = match place {
            Place::Hill => view! {
                <Hill />
                <Flowers flowers />
            }
            .into_any(),
            Place::Gym => view! { <Gym sky /> }.into_any(),
            Place::Trail => view! { <Trail /> }.into_any(),
            Place::Mat => view! { <Mat sky /> }.into_any(),
            Place::Beach => view! { <Beach /> }.into_any(),
        };
        view! {
            <svg data-place class=class>
                <Layer>{surroundings}</Layer>
            </svg>
        }
    };
    view! { <For each=move || seen.get() key=|(id, _)| *id children=view /> }
}

/// What the picture moves over the upper edge gets the colour of the strip behind the clock there,
/// or it would be cut off in a straight line. Without that, nothing is seen of this.
#[component]
fn UpperEdge(place: Memo<Place>) -> impl IntoView {
    let is_outdoors = Memo::new(move |_| place.get().is_outdoors());
    view! {
        <div
            class="pointer-events-none absolute inset-x-0 top-0 h-8 bg-linear-to-b/srgb from-sky-top from-20% to-transparent transition-opacity duration-slide"
            class:opacity-0=move || !is_outdoors.get()
        ></div>
        <div
            class="pointer-events-none absolute inset-x-0 top-0 h-8 bg-linear-to-b/srgb from-wall from-20% to-transparent transition-opacity duration-slide"
            class:opacity-0=is_outdoors
        ></div>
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
