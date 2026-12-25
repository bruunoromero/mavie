//! The flowers of the week, on the hill around Mavie.

use crate::i18n::*;
use leptos::prelude::*;
use mavie_rules::InBloom;

/// Where each flower stands, on the scene's square of 400, in the order in which they bloom.
/// A phone shows only the middle of the square, and the sheet covers the lowest part.
const PLACES: [(u32, u32); 7] = [
    (112, 332),
    (288, 328),
    (254, 348),
    (146, 352),
    (282, 370),
    (118, 374),
    (200, 366),
];

/// One for each of `flowers`, in bloom or a bud. A change moves only the flower it is about.
#[component]
pub fn Flowers(flowers: Signal<Vec<bool>>) -> impl IntoView {
    let place = |(index, (x, y))| {
        let flower = move || flowers.with(|flowers| flowers.get(index).copied());
        let is_there = Memo::new(move |_| flower().is_some());
        let blooms = Memo::new(move |_| flower() == Some(true));
        view! {
            <Show when=move || is_there.get()>
                <Flower x y blooms />
            </Show>
        }
    };
    PLACES.into_iter().enumerate().map(place).collect_view()
}

/// The same for VoiceOver, which finds it where they stand. It lies over the scene, because
/// nothing in a hidden drawing can have a name.
#[component]
pub fn FlowersInWords(in_bloom: InBloom) -> impl IntoView {
    let i18n = use_i18n();
    let name = match in_bloom {
        InBloom::None => t_string!(i18n, week.none),
        InBloom::First => t_string!(i18n, week.first),
        InBloom::Second => t_string!(i18n, week.second),
        InBloom::Third => t_string!(i18n, week.third),
        InBloom::More => t_string!(i18n, week.more),
    };
    view! {
        <div class="pointer-events-none absolute inset-x-0 bottom-7 h-20" role="img" aria-label=name />
    }
}

/// The five petals around the middle of a flower, which has a radius of 6.
#[component]
pub fn Petals() -> impl IntoView {
    let petal = |turn: u32| {
        view! { <ellipse cy="-9" rx="6" ry="9" transform=format!("rotate({turn})") /> }
    };
    (0..5).map(|turn| petal(turn * 72)).collect_view()
}

#[component]
fn Flower(x: u32, y: u32, blooms: Memo<bool>) -> impl IntoView {
    let bud = move || {
        if blooms.get() {
            "scale-0 fill-bud transition duration-slide"
        } else {
            "scale-100 fill-bud transition duration-slide"
        }
    };
    let bloom = move || {
        if blooms.get() {
            "scale-100 fill-flower transition duration-slide ease-spring"
        } else {
            "scale-0 fill-flower transition duration-slide ease-spring"
        }
    };
    view! {
        <g transform=format!("translate({x} {y})")>
            <path class="fill-none stroke-stem" d="M0 0C-2 -14 2 -20 0 -32" stroke-width="4" />
            <g transform="translate(0 -32)">
                <ellipse class=bud rx="6" ry="9" />
                <g class=bloom>
                    <Petals />
                    <circle class="fill-flower-heart" r="6" />
                </g>
            </g>
        </g>
    }
}
