//! "What got boring?", in place of what the home says otherwise, the Themes to choose from if that
//! is the activity, and what Mavie says to an answer.

use crate::{
    app::Backend,
    components::{Choice, ChoiceGrid, ChoiceList, QuietAction},
    i18n::*,
    pages::Pages,
    theme,
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, BoredomAnswer};

/// Title and lead. `is_picking` is whether the owner said that it is the activity.
pub fn words(i18n: I18nContext<Locale>, is_picking: bool) -> (&'static str, &'static str) {
    if is_picking {
        let lead = t_string!(i18n, boredom.pick_lead);
        (t_string!(i18n, boredom.pick), lead)
    } else {
        (
            t_string!(i18n, boredom.ask),
            t_string!(i18n, boredom.ask_lead),
        )
    }
}

/// Needs a screen that asks.
#[component]
pub fn BoredomAnswers(
    is_picking: bool,
    /// Shows the Themes, or the question again.
    pick: Callback<bool>,
    /// What to say once the answer is saved.
    said: RwSignal<Option<&'static str>>,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let answer = move |answer: BoredomAnswer| {
        said.set(match answer {
            BoredomAnswer::NoteInEveryNudge(true) => Some(t_string!(i18n, boredom.more_notes)),
            BoredomAnswer::NoteInEveryNudge(false) => Some(t_string!(i18n, boredom.fewer_notes)),
            BoredomAnswer::Theme(_) => Some(t_string!(i18n, theme.accepted)),
            _ => None,
        });
        backend.act(Action::AnswerBoredom(answer));
        if let Some(page) = answer.leads_to() {
            pages.open(page);
        }
    };
    let screen = backend.screen;
    if is_picking {
        let themes = screen.with_untracked(|screen| {
            let themes = screen.as_ref().map(|it| it.themes_to_choose.clone());
            themes.unwrap_or_default()
        });
        let choices = themes.into_iter().map(move |theme| {
            let theme::Words { name, about, .. } = theme::words(i18n, theme);
            let on_tap = move |_| answer(BoredomAnswer::Theme(theme));
            view! { <Choice label=name detail=about disabled=busy on_tap /> }
        });
        return view! {
            <ChoiceList>{choices.collect_view()}</ChoiceList>
            <QuietAction
                label=t_string!(i18n, boredom.back)
                disabled=busy
                on_tap=move |_| pick.run(false)
            />
        }
        .into_any();
    }
    let about_messages = move |_| {
        let messages =
            |screen: &_| Option::as_ref(screen).map(mavie_rules::Screen::answer_about_messages);
        if let Some(messages) = screen.with_untracked(messages) {
            answer(messages);
        }
    };
    view! {
        <ChoiceGrid>
            <Choice
                label=t_string!(i18n, boredom.time)
                detail=()
                disabled=busy
                on_tap=move |_| answer(BoredomAnswer::Times)
            />
            <Choice
                label=t_string!(i18n, boredom.messages)
                detail=()
                disabled=busy
                on_tap=about_messages
            />
            <Choice
                label=t_string!(i18n, boredom.anime)
                detail=()
                disabled=busy
                on_tap=move |_| answer(BoredomAnswer::Anime)
            />
            <Choice
                label=t_string!(i18n, boredom.activity)
                detail=()
                disabled=busy
                on_tap=move |_| pick.run(true)
            />
        </ChoiceGrid>
        <QuietAction
            label=t_string!(i18n, boredom.close)
            disabled=busy
            on_tap=move |_| answer(BoredomAnswer::Close)
        />
    }
    .into_any()
}

/// What Mavie says to the answer, once the home says something else again. It goes when that
/// changes.
#[component]
pub fn BoredomResponse<T>(
    said: RwSignal<Option<&'static str>>,
    /// What the home says, unless it asks or has no screen.
    message: Memo<Option<T>>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    Effect::new(move |before: Option<Option<T>>| {
        let message = message.get();
        if before.flatten().is_some_and(|it| Some(it) != message) {
            said.set(None);
        }
        message
    });
    let words = move || said.get().filter(|_| message.with(Option::is_some));
    view! {
        <div role="status">
            {move || {
                words()
                    .map(|words| {
                        view! {
                            <p
                                data-proposal
                                class="mt-4 rounded-card border border-line px-4 py-3 font-medium text-pretty"
                            >
                                {words}
                            </p>
                        }
                    })
            }}
        </div>
    }
}
