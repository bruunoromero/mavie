//! The Tiny Versions as the owner can choose them, and as they are called.

use crate::{
    components::{Choice, ChoiceList},
    i18n::*,
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Anime, TinyVersion};

/// Offers all of them, of equal weight. `anime` is what the owner watches, if it is known.
#[component]
pub fn TinyVersions(
    anime: Memo<Option<Anime>>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_pick: Callback<TinyVersion>,
) -> impl IntoView {
    let i18n = use_i18n();
    let choice = move |tiny| {
        let (label, detail) = match tiny {
            TinyVersion::TreadmillEpisode => (
                t_string!(i18n, tiny.episode),
                episode(i18n, anime, t_string!(i18n, tiny.episode_detail)).into_any(),
            ),
            TinyVersion::AtHome => (
                t_string!(i18n, tiny.at_home),
                t_string!(i18n, tiny.at_home_detail).into_any(),
            ),
        };
        view! { <Choice label detail disabled on_tap=move |_| on_pick.run(tiny) /> }
    };
    view! { <ChoiceList>{TinyVersion::ALL.map(choice)}</ChoiceList> }
}

/// Which episode is next, or `unknown` while Mavie knows no anime. It changes in place.
pub fn episode(
    i18n: I18nContext<Locale>,
    anime: Memo<Option<Anime>>,
    unknown: &'static str,
) -> impl IntoView {
    move || match anime.get() {
        Some(Anime { name, next_episode }) => {
            t!(i18n, anime.which, name, episode = next_episode).into_any()
        }
        None => unknown.into_any(),
    }
}
