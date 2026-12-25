//! What Mavie proposes on a calm home, in a quiet card between what matters now and the foot. Only
//! the Boredom Question isn't there (`boredom.rs`).

use crate::{
    app::Backend,
    components::{ActionPair, QuietAction},
    i18n::*,
    theme,
};
use leptos::prelude::*;
use mavie_rules::{Action, Proposal, Setting};

/// What Mavie says by themselves below what matters now: outlined only. The end of its content
/// brings the room below.
#[component]
pub fn QuietCard(children: Children) -> impl IntoView {
    view! {
        <section data-proposal class="mt-3 rounded-card border border-line px-4 pt-2.5">
            {children()}
        </section>
    }
}

/// There is at most one. Once it has an answer, its room stays for as long as the home says the
/// same as before, or everything above it would move under the finger.
#[component]
pub fn ProposalCard<T>(
    proposal: Memo<Option<Proposal>>,
    /// What the home says above it.
    message: Memo<T>,
    backend: Backend,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let i18n = use_i18n();
    // What Mavie says to the last answer.
    let reply = RwSignal::new("");
    let room = Memo::new(move |before: Option<&Option<(T, Proposal)>>| {
        let message = message.get();
        match proposal.get() {
            Some(proposal) => Some((message, proposal)),
            // Without words there was no answer here, but in the settings.
            None => before
                .cloned()
                .flatten()
                .filter(|(it, _)| *it == message && !reply.get_untracked().is_empty()),
        }
    });
    let shown = Memo::new(move |_| room.with(|room| room.as_ref().map(|(_, proposal)| *proposal)));
    let is_answered = Memo::new(move |_| proposal.with(Option::is_none));
    let answer = move |label, action: Action, words| {
        let on_tap = move |_| {
            reply.set(words);
            backend.act(action.clone());
        };
        view! { <QuietAction label disabled=backend.busy on_tap /> }
    };
    move || {
        shown.get().and_then(|proposal| {
            let (ask, name, about, accept, decline) = match proposal {
                // It takes the place of what the home says.
                Proposal::BoredomQuestion => return None,
                Proposal::TwoDays => {
                    let accept = answer(
                        t_string!(i18n, two_days.accept),
                        Action::Set(Setting::TWO_DAYS),
                        t_string!(i18n, two_days.accepted),
                    );
                    let decline = answer(
                        t_string!(i18n, two_days.decline),
                        Action::Set(Setting::THREE_DAYS),
                        t_string!(i18n, two_days.declined),
                    );
                    let name = t_string!(i18n, two_days.title);
                    (None, name, t_string!(i18n, two_days.about), accept, decline)
                }
                Proposal::Theme(theme) => {
                    let words = theme::words(i18n, theme);
                    let accept = answer(
                        t_string!(i18n, theme.accept),
                        Action::AcceptTheme(theme),
                        t_string!(i18n, theme.accepted),
                    );
                    let decline = answer(
                        t_string!(i18n, theme.decline),
                        Action::DeclineTheme(theme),
                        t_string!(i18n, theme.declined),
                    );
                    let ask = t_string!(i18n, theme.offer);
                    (Some(ask), words.name, words.about, accept, decline)
                }
            };
            Some(view! {
                <QuietCard>
                    <div class="grid items-center pb-1 *:col-start-1 *:row-start-1">
                        <div class:invisible=is_answered>
                            {ask.map(|ask| view! { <p class="text-small opacity-85">{ask}</p> })}
                            <h2 class="mt-0.5 text-lead font-semibold">{name}</h2>
                            <p class="text-pretty">{about}</p>
                            <div class="mt-2 pb-1.5">
                                <ActionPair>{accept} {decline}</ActionPair>
                            </div>
                        </div>
                        <p role="status" class="pb-2 font-medium text-pretty">
                            {move || is_answered.get().then(|| reply.get())}
                        </p>
                    </div>
                </QuietCard>
            })
        })
    }
}
