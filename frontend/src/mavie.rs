//! The drawing of Mavie: the M of the icon, with a face.

use leptos::prelude::*;

/// A point in Mavie's own square, 512 wide.
pub type Point = (f64, f64);

/// Where each part of Mavie is. Any pose in between two others can be drawn too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Left foot, left hand, waist, right hand, right foot: the line of the body.
    pub body: [Point; 5],
    pub head: Point,
}

impl Pose {
    pub const STAND: Self = Self {
        body: [
            (150., 394.),
            (146., 232.),
            (256., 316.),
            (366., 232.),
            (362., 394.),
        ],
        head: (256., 186.),
    };
}

/// Part of a scene: goes inside its `<svg>`, with the left top corner at `x` and `y`.
#[component]
pub fn Mavie(#[prop(into)] pose: Signal<Pose>, x: f64, y: f64, size: f64) -> impl IntoView {
    let body = move || {
        let [first, rest @ ..] = pose.get().body.map(|(x, y)| format!("{x} {y}"));
        format!("M{first}L{}", rest.join("L"))
    };
    let head = move || {
        let (x, y) = pose.get().head;
        format!("translate({x} {y})")
    };

    view! {
        <svg x=x y=y width=size height=size viewBox="0 0 512 512" overflow="visible">
            <ellipse cx="256" cy="424" rx="170" ry="15" opacity=".17" />
            <path
                class="fill-none stroke-mavie-body"
                stroke-width="58"
                stroke-linecap="round"
                stroke-linejoin="round"
                d=body
            />
            <g transform=head>
                <circle class="fill-mavie-head" r="50" />
                <g class="fill-none stroke-mavie-face" stroke-linecap="round">
                    <path d="M-18 -4v2M18 -4v2" stroke-width="13" />
                    <path d="M-9 16q9 8 18 0" stroke-width="8" />
                </g>
            </g>
        </svg>
    }
}
