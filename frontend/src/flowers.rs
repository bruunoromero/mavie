//! The flowers of the week, on the hill around Mavie.

use crate::i18n::*;
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::InBloom;

/// Where each flower stands, on the scene's square of 400, in the order in which they bloom.
/// A phone shows only the middle of the square, and the panel covers the lowest part.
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
    view! { <g data-tour="flowers">{PLACES.into_iter().enumerate().map(place).collect_view()}</g> }
}

/// The same for VoiceOver, which finds it where they stand. It lies over the scene, because
/// nothing in a hidden drawing can have a name.
#[component]
pub fn FlowersInWords(in_bloom: InBloom) -> impl IntoView {
    let i18n = use_i18n();
    let open = |flowers| match flowers {
        1 => t_string!(i18n, week.one).to_owned(),
        _ => capitalized(&t_string!(i18n, week.open, number = number(i18n, flowers))),
    };
    let name = match in_bloom {
        InBloom::Room(1) => t_string!(i18n, week.room_for_one).to_owned(),
        InBloom::Room(target) => t_string!(i18n, week.room, number = number(i18n, target)),
        InBloom::Open(flowers) => open(flowers),
        InBloom::Target(flowers) => t_string!(i18n, week.target, open = open(flowers)),
        InBloom::More(1) => t_string!(i18n, week.more_than_one).to_owned(),
        InBloom::More(target) => t_string!(i18n, week.more, number = number(i18n, target)),
    };
    view! {
        <div class="pointer-events-none absolute inset-x-0 bottom-7 h-20" role="img" aria-label=name />
    }
}

fn number(i18n: I18nContext<Locale>, flowers: u8) -> &'static str {
    match flowers {
        ..=2 => t_string!(i18n, week.number.two),
        3 => t_string!(i18n, week.number.three),
        4 => t_string!(i18n, week.number.four),
        5 => t_string!(i18n, week.number.five),
        6 => t_string!(i18n, week.number.six),
        7.. => t_string!(i18n, week.number.seven),
    }
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters.clone()).collect()
}

/// What Mavie says of the flower that a check-in just opened.
pub fn opened_in_words(i18n: I18nContext<Locale>, in_bloom: InBloom) -> String {
    let ordinal = |flower| match flower {
        ..=1 => t_string!(i18n, check_in.opened.ordinal.first),
        2 => t_string!(i18n, check_in.opened.ordinal.second),
        3 => t_string!(i18n, check_in.opened.ordinal.third),
        4 => t_string!(i18n, check_in.opened.ordinal.fourth),
        5 => t_string!(i18n, check_in.opened.ordinal.fifth),
        6 => t_string!(i18n, check_in.opened.ordinal.sixth),
        7.. => t_string!(i18n, check_in.opened.ordinal.seventh),
    };
    match in_bloom {
        InBloom::Room(_) => t_string!(i18n, check_in.done_lead).to_owned(),
        InBloom::Open(1) => t_string!(i18n, check_in.opened.first).to_owned(),
        InBloom::Open(it) => t_string!(i18n, check_in.opened.another, ordinal = ordinal(it)),
        InBloom::Target(it) => t_string!(i18n, check_in.opened.target, ordinal = ordinal(it)),
        InBloom::More(_) => t_string!(i18n, check_in.opened.more).to_owned(),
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
