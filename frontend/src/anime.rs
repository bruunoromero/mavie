//! What the owner watches on the treadmill: a page to say it, and a row in the settings that
//! leads there.

use crate::{
    app::Backend,
    components::{
        MainAction, SettingsAction, SettingsGroup, SettingsSection, SettingsText, TextField,
    },
    i18n::*,
    pages::Pages,
};
use leptos::prelude::*;
use mavie_rules::{Action, Anime, Page, Screen};

/// What is in the two fields.
#[derive(Clone, Default)]
struct Typed {
    name: String,
    episode: String,
}

/// What the owner is typing. It is no draft, because it is quickly typed again, but it stays
/// while the page is open: a failed save takes the screen away for a moment, and the page with
/// it.
#[derive(Clone, Copy)]
pub struct AnimeForm {
    /// Once the owner typed anything.
    typed: RwSignal<Option<Typed>>,
    /// What was last sent to be saved.
    sent: StoredValue<Option<Anime>>,
}

impl AnimeForm {
    pub fn new() -> Self {
        Self {
            typed: RwSignal::new(None),
            sent: StoredValue::new(None),
        }
    }

    /// Whether anything would be lost without it.
    pub fn is_typed(self) -> bool {
        self.typed.with(Option::is_some)
    }

    /// Call it when the page closes.
    pub fn forget(self) {
        self.typed.set(None);
        self.sent.set_value(None);
    }
}

/// Needs a screen. Closes by itself once one shows what was saved.
#[component]
pub fn AnimeEditor(form: AnimeForm, backend: Backend, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let Backend { screen, busy, .. } = backend;
    let first = untrack(|| form.typed.get()).unwrap_or_else(|| {
        let anime = untrack(|| known(screen));
        let saved = anime.map(|anime| Typed {
            name: anime.name,
            episode: anime.next_episode.to_string(),
        });
        saved.unwrap_or_default()
    });
    let fields = RwSignal::new(first.clone());
    let typed = move |change: &dyn Fn(&mut Typed)| {
        fields.update(change);
        form.typed.set(Some(fields.get_untracked()));
    };
    let anime = Memo::new(move |_| fields.with(|it| Anime::typed(&it.name, &it.episode)));
    let save = move |_| {
        if let Some(anime) = anime.get_untracked() {
            form.sent.set_value(Some(anime.clone()));
            backend.act(Action::SetAnime(anime));
        }
    };
    Effect::new(move |_| {
        let known = known(screen);
        if known.is_some() && known == form.sent.get_value() {
            form.forget();
            pages.replace(pages.opened_from());
        }
    });

    view! {
        // The keyboard's own key taps the button. Nothing else may follow, such as a new page.
        <form class="grid grid-cols-1 gap-3.5" on:submit=move |event| event.prevent_default()>
            <p class="text-pretty">{t_string!(i18n, anime.intro)}</p>
            <TextField
                label=t_string!(i18n, anime.name)
                value=first.name
                on_input=move |name| typed(&|fields| fields.name.clone_from(&name))
                attr:maxlength=Anime::LONGEST_NAME
                attr:autocapitalize="words"
            />
            <TextField
                label=t_string!(i18n, anime.next_episode)
                value=first.episode
                on_input=move |episode| typed(&|fields| fields.episode.clone_from(&episode))
                attr:inputmode="numeric"
                attr:placeholder="1"
            />
            <MainAction
                label=t_string!(i18n, anime.save)
                disabled=Signal::derive(move || busy.get() || anime.with(Option::is_none))
                on_tap=save
            />
        </form>
    }
}

/// So that the owner can say it before the day they need it.
#[component]
pub fn AnimeSetting(backend: Backend, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let anime = Memo::new(move |_| known(backend.screen));
    let label = move || match anime.get() {
        Some(anime) => anime.name.into_any(),
        None => t_string!(i18n, anime.choose).into_any(),
    };
    let episode = move || {
        let episode = anime.get()?.next_episode;
        Some(t!(i18n, anime.episode, episode))
    };
    view! {
        <SettingsSection title=t_string!(i18n, anime.title)>
            <SettingsGroup>
                <SettingsText text=t_string!(i18n, anime.intro) />
                <SettingsAction label on_tap=move |_| pages.open(Page::Anime)>
                    {episode}
                </SettingsAction>
            </SettingsGroup>
        </SettingsSection>
    }
}

/// What the owner watches, as far as the backend said.
pub fn known(screen: RwSignal<Option<Screen>>) -> Option<Anime> {
    screen.with(|screen| screen.as_ref()?.anime.clone())
}
