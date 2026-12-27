//! The drawing of Mavie: the M of the icon, with a face.

use crate::motion::{Face, Point, Pose, move_mavie};
use leptos::prelude::*;
use mavie_rules::Celebration;

/// Part of a scene: goes inside its `<svg>`, with the left top corner at `at`.
#[component]
pub fn Mavie(
    #[prop(into)] pose: Signal<Pose>,
    celebration: Signal<Option<Celebration>>,
    is_covered: Signal<bool>,
    has_shoes: Signal<bool>,
    has_sunglasses: Signal<bool>,
    at: Signal<Point>,
    size: f64,
) -> impl IntoView {
    let figure = move_mavie(pose, at, celebration, is_covered);
    let leap = move || {
        let leap = figure.get().leap;
        format!(
            "translate({:.1} {:.1}) rotate({:.1} 256 300)",
            leap.x, leap.y, leap.turn
        )
    };
    let body = move || {
        let body = figure.get().shape.body;
        let [first, rest @ ..] = body.map(|[x, y]| format!("{x:.1} {y:.1}"));
        format!("M{first}L{}", rest.join("L"))
    };
    let feet = move || {
        let [left, _, _, _, right] = figure.get().shape.body;
        [left, right]
    };
    let head = move || {
        let shape = figure.get().shape;
        let [x, y] = shape.head;
        format!("translate({x:.1} {y:.1}) rotate({:.1})", shape.tilt)
    };
    let face = Memo::new(move |_| figure.get().face);
    let eyes = move || match face.get() {
        Face::Smiling => "M-18 -4v2M18 -4v2",
        Face::Laughing => "M-26 -4q8 -12 16 0M10 -4q8 -12 16 0",
        Face::EyesClosed => "M-26 -4q8 8 16 0M10 -4q8 8 16 0",
    };
    let eye_width = move || match face.get() {
        Face::Smiling => "13",
        Face::Laughing | Face::EyesClosed => "8",
    };
    let mouth = move || match face.get() {
        Face::Smiling | Face::EyesClosed => "M-9 16q9 8 18 0",
        Face::Laughing => "M-14 14q14 18 28 0",
    };

    view! {
        <svg
            data-mavie
            x=move || figure.get().shape.at[0]
            y=move || figure.get().shape.at[1]
            width=size
            height=size
            viewBox="0 0 512 512"
            overflow="visible"
        >
            <ellipse cx="256" cy="424" rx="170" ry="15" opacity=".17" />
            <g transform=leap>
                <path
                    class="fill-none stroke-mavie-body"
                    stroke-width="58"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    d=body
                />
                <Show when=move || has_shoes.get()>
                    <Shoe foot=Signal::derive(move || feet()[0]) />
                    <Shoe foot=Signal::derive(move || feet()[1]) />
                </Show>
                <g transform=head>
                    <circle class="fill-mavie-head" r="50" />
                    <g class="fill-none stroke-mavie-face" stroke-linecap="round">
                        <path d=eyes stroke-width=eye_width />
                        <path d=mouth stroke-width="8" />
                    </g>
                    <Show when=move || has_sunglasses.get()>
                        <Sunglasses />
                    </Show>
                </g>
            </g>
        </svg>
    }
}

/// On the head, over the eyes whatever they do, and above the mouth.
#[component]
fn Sunglasses() -> impl IntoView {
    view! {
        <path
            class="fill-none stroke-sunglasses"
            d="M-45 -12L-36 -13H36L45 -12"
            stroke-width="6"
            stroke-linecap="round"
        />
        <path
            class="fill-sunglasses"
            d="M-39 -16H-4V-8Q-5 9 -21 9Q-38 9 -39 -8zM39 -16H4V-8Q5 9 21 9Q38 9 39 -8z"
        />
        <path
            class="fill-none stroke-glint"
            d="M-31 -5l6 -6M12 -5l6 -6"
            stroke-width="4"
            stroke-linecap="round"
        />
    }
}

/// On the ground, around the end of a leg.
#[component]
fn Shoe(foot: Signal<[f64; 2]>) -> impl IntoView {
    let place = move || {
        let [x, y] = foot.get();
        format!("translate({x:.1} {:.1})", y + 30.)
    };
    view! {
        <g transform=place>
            <path class="fill-shoe" d="M-36 0v-34h52q6 16 34 18q14 4 12 16z" />
            <path class="stroke-sole" d="M-38 0h102" stroke-width="10" stroke-linecap="round" />
        </g>
    }
}
