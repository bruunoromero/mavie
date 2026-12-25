//! What the Themes are called, and the one that the owner accepted in the settings.

use crate::{
    app::Backend,
    components::{SettingsAction, SettingsGroup, SettingsSection},
    i18n::*,
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, Theme};

pub struct Words {
    pub name: &'static str,
    /// What it is.
    pub about: &'static str,
    /// What Mavie says about it when it is time to move.
    pub on_the_way: &'static str,
}

pub fn words(i18n: I18nContext<Locale>, theme: Theme) -> Words {
    macro_rules! words {
        ($theme:ident) => {
            Words {
                name: t_string!(i18n, theme.$theme.name),
                about: t_string!(i18n, theme.$theme.about),
                on_the_way: t_string!(i18n, theme.$theme.on_the_way),
            }
        };
    }
    match theme {
        Theme::NewPlaylist => words!(new_playlist),
        Theme::SavedEpisode => words!(saved_episode),
        Theme::OldFavorite => words!(old_favorite),
        Theme::BackAndForth => words!(back_and_forth),
        Theme::SurpriseMachine => words!(surprise_machine),
        Theme::WalkWithStory => words!(walk_with_story),
        Theme::DanceFloor => words!(dance_floor),
        Theme::CharacterWorkout => words!(character_workout),
    }
}

/// Only there while the owner goes by a Theme, to end it early.
#[component]
pub fn ThemeSetting(backend: Backend) -> impl IntoView {
    let i18n = use_i18n();
    let theme = Memo::new(move |_| backend.screen.with(|screen| screen.as_ref()?.theme));
    move || {
        theme.get().map(|theme| {
            let Words { name, about, .. } = words(i18n, theme);
            view! {
                <SettingsSection title=t_string!(i18n, theme.title)>
                    <SettingsGroup>
                        <div class="py-3.5">
                            <p class="font-medium">{name}</p>
                            <p class="mt-0.5 text-pretty">{about}</p>
                        </div>
                        <SettingsAction
                            label=t_string!(i18n, theme.end)
                            disabled=backend.busy
                            on_tap=move |_| backend.act(Action::EndTheme(theme))
                        />
                    </SettingsGroup>
                </SettingsSection>
            }
        })
    }
}
