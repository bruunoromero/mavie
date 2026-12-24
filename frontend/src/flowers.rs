//! The flowers of the week, on the hill around Mavie.

use leptos::prelude::*;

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
