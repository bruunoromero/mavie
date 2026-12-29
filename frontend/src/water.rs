//! The bottle that the owner taps, and what Mavie says to it.

use crate::{app::Backend, i18n::*};
use leptos::{html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::BottleResponse;

pub fn words(i18n: I18nContext<Locale>, response: BottleResponse) -> &'static str {
    match response {
        BottleResponse::First => t_string!(i18n, water.first),
        BottleResponse::Target => t_string!(i18n, water.target_met),
        BottleResponse::More => t_string!(i18n, water.more),
    }
}

/// Adds a bottle with each tap, and shows how many there are today.
#[component]
pub fn BottleButton(backend: Backend, node_ref: NodeRef<html::Button>) -> impl IntoView {
    let i18n = use_i18n();
    let Backend { screen, busy, .. } = backend;
    // How many, and the target for as long as they are measured against it.
    let count = Memo::new(move |_| {
        screen.with(|screen| {
            screen
                .as_ref()
                .map(|screen| (screen.bottles, screen.bottles_target()))
        })
    });
    let count_view = move || {
        let (bottles, target) = count.get()?;
        Some(match target {
            Some(target) => t!(i18n, water.count_of, bottles, target).into_any(),
            None => t!(i18n, water.count, bottles).into_any(),
        })
    };
    let level = Signal::derive(move || match count.get() {
        Some((bottles, Some(target))) => f64::from(bottles) / f64::from(target),
        Some((1.., None)) => 1.,
        Some((0, None)) | None => 0.,
    });
    let on_tap = move |_| {
        if let Some(add) = screen.with_untracked(|screen| Some(screen.as_ref()?.add_bottle())) {
            backend.act(add);
        }
    };
    view! {
        // The owner may tap for several. A button that is really disabled would lose the focus.
        <button
            node_ref=node_ref
            class="pressable flex min-h-14 min-w-0 flex-1 basis-36 items-center gap-2.5 rounded-action bg-card py-1.5 pr-3 pl-2.5 text-left font-medium"
            aria-disabled=move || busy.get().to_string()
            on:click=on_tap
        >
            <Bottle level />
            <span class="min-w-0">
                <span class="block text-body leading-tight font-semibold">{count_view}</span>
                " "
                <span class="mt-0.5 block text-small leading-tight opacity-80">
                    {t_string!(i18n, water.add)}
                    <span class="sr-only">" " {t_string!(i18n, water.of_water)}</span>
                </span>
            </span>
        </button>
    }
}

/// Filled up to `level`, from 0 to 1.
#[component]
fn Bottle(#[prop(into)] level: Signal<f64>) -> impl IntoView {
    // Its surface goes from below the bottle to just under the neck.
    let lowered = move || format!("translateY({:.1}px)", 34. * (1. - level.get()));
    view! {
        <svg class="h-11 w-6.5 shrink-0" viewBox="0 0 30 52" aria-hidden="true">
            <clipPath id="bottle">
                <rect x="3" y="11" width="24" height="39" rx="8" />
            </clipPath>
            <rect class="fill-bottle-cap" x="8" y="1" width="14" height="9" rx="3" />
            <g clip-path="url(#bottle)">
                <rect class="fill-sheet" x="3" y="11" width="24" height="39" />
                <path
                    class="fill-water stroke-ink transition-transform duration-slide ease-spring"
                    style:transform=lowered
                    d="M-2 18h34v80h-34z"
                    stroke-width="1.5"
                />
            </g>
            <rect
                class="fill-none stroke-ink"
                x="3"
                y="11"
                width="24"
                height="39"
                rx="8"
                stroke-width="2.5"
            />
        </svg>
    }
}
