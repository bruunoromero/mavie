//! Where Mavie is, when that isn't the hill. Drawn on the scene's square of 400, of which a
//! phone shows only the middle.

use leptos::prelude::*;
use mavie_rules::Sky;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Hill,
    /// At home, before setting off.
    Room,
    /// Where the owner is going, with shoes on.
    Gym,
    /// At home, on a mat, where ten minutes are enough.
    Mat,
}

impl Place {
    /// The left top corner of Mavie, so that they stand on the floor or the hill.
    pub fn of_mavie(self) -> (f64, f64) {
        match self {
            Self::Hill => (112., 150.),
            Self::Room => (112., 168.),
            Self::Gym => (98., 180.),
            Self::Mat => (112., 174.),
        }
    }
}

#[component]
pub fn Room(sky: Signal<Sky>) -> impl IntoView {
    view! {
        <Indoors sky />
        <ellipse class="fill-rug" cx="200" cy="338" rx="150" ry="20" opacity=".55" />
    }
}

#[component]
pub fn Gym(sky: Signal<Sky>) -> impl IntoView {
    view! {
        <Indoors sky />
        <path class="fill-treadmill" d="M88 326h172l16 18H78z" />
        <path class="stroke-treadmill" d="M256 336L286 190" stroke-width="12" stroke-linecap="round" />
        <g transform="rotate(8 281 169)">
            <rect class="fill-treadmill" x="242" y="142" width="78" height="54" rx="9" />
            <rect class="fill-treadmill-screen" x="249" y="149" width="64" height="40" rx="4" />
        </g>
        <path class="fill-treadmill" d="M274 158l18 13l-20 9z" />
    }
}

#[component]
pub fn Mat(sky: Signal<Sky>) -> impl IntoView {
    view! {
        <Indoors sky />
        <path class="fill-water" d="M102 316h196l22 30H80z" />
    }
}

/// Wall, floor, and a window with the same sky as over the hill.
#[component]
fn Indoors(sky: Signal<Sky>) -> impl IntoView {
    let sun_height = move || match sky.get() {
        Sky::Sunset => "150",
        Sky::Morning | Sky::Afternoon | Sky::Night => "112",
    };
    view! {
        <path class="fill-wall" d="M0 0h400v400H0z" />
        <path class="fill-floor" d="M0 305h400v95H0z" />
        <rect class="fill-wood" x="92" y="72" width="116" height="126" rx="14" />
        // Cuts off what sticks out of the glass.
        <svg x="100" y="80" width="100" height="110" viewBox="0 80 100 110">
            <path class="fill-sky-low" d="M0 80h100v110H0z" />
            <circle class="fill-sun" cx="68" cy=sun_height r="17" />
            <path class="fill-hill-mid" d="M-5 168q40 -34 110 0v30H-5z" />
        </svg>
    }
}
