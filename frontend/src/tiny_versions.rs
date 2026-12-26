//! The Tiny Versions as the owner can choose them, and as they are called.

use crate::{
    components::{Choice, ChoiceList},
    i18n::*,
};
use leptos::prelude::*;
use mavie_rules::TinyVersion;

/// Offers these, of equal weight.
#[component]
pub fn TinyVersions(
    offered: Vec<TinyVersion>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_pick: Callback<TinyVersion>,
) -> impl IntoView {
    let i18n = use_i18n();
    let choice = move |tiny| {
        let (label, detail) = match tiny {
            TinyVersion::TreadmillEpisode => (
                t_string!(i18n, tiny.episode),
                t_string!(i18n, tiny.episode_detail),
            ),
            TinyVersion::AtHome => (
                t_string!(i18n, tiny.at_home),
                t_string!(i18n, tiny.at_home_detail),
            ),
            TinyVersion::WalkOutside => (
                t_string!(i18n, tiny.walk),
                t_string!(i18n, tiny.walk_detail),
            ),
            TinyVersion::AtGym => (
                t_string!(i18n, tiny.at_gym),
                t_string!(i18n, tiny.at_gym_detail),
            ),
        };
        view! { <Choice label detail disabled on_tap=move |_| on_pick.run(tiny) /> }
    };
    view! { <ChoiceList>{offered.into_iter().map(choice).collect_view()}</ChoiceList> }
}
