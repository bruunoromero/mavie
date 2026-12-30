//! What Mavie proposes on a calm home, in a quiet card between what matters now and the foot:
//! outlined only.

use crate::{
    app::Backend,
    components::{ActionPair, QuietAction},
    i18n::*,
    pages::Pages,
};
use leptos::prelude::*;
use mavie_rules::{Action, Page, Proposal, Setting};

/// There is at most one. Once it has an answer, its room stays for as long as the home says the
/// same as before, or everything above it would move under the finger.
#[component]
pub fn ProposalCard<T>(
    proposal: Memo<Option<Proposal>>,
    /// What the home says above it.
    message: Memo<T>,
    backend: Backend,
    pages: Pages,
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
    let answer = move |label, action: Action, words, leads_to: Option<Page>| {
        let on_tap = move |_| {
            reply.set(words);
            backend.act(action.clone());
            if let Some(page) = leads_to {
                pages.open(page);
            }
        };
        view! { <QuietAction label disabled=backend.busy on_tap /> }
    };
    move || {
        shown.get().map(|proposal| {
            let (title, about, accept, decline) = match proposal {
                Proposal::TwoDays => (
                    t_string!(i18n, two_days.title),
                    t_string!(i18n, two_days.about),
                    answer(
                        t_string!(i18n, two_days.accept),
                        Action::Set(Setting::TWO_DAYS),
                        t_string!(i18n, two_days.accepted),
                        None,
                    ),
                    answer(
                        t_string!(i18n, two_days.decline),
                        Action::Set(Setting::THREE_DAYS),
                        t_string!(i18n, two_days.declined),
                        None,
                    ),
                ),
                Proposal::WorkoutPlan => (
                    t_string!(i18n, make_plan.title),
                    t_string!(i18n, make_plan.about),
                    // Its words are there once the owner comes back.
                    answer(
                        t_string!(i18n, make_plan.accept),
                        Action::AnswerPlanProposal,
                        t_string!(i18n, make_plan.accepted),
                        Some(Page::WorkoutPlan),
                    ),
                    answer(
                        t_string!(i18n, make_plan.decline),
                        Action::AnswerPlanProposal,
                        t_string!(i18n, make_plan.declined),
                        None,
                    ),
                ),
            };
            // The end of its content brings the room below.
            view! {
                <section data-proposal class="mt-3 animate-enter rounded-card border border-line px-4 pt-2.5">
                    <div class="grid items-center pb-1 *:col-start-1 *:row-start-1">
                        <div class:invisible=is_answered>
                            <h2 class="mt-0.5 text-lead font-semibold">{title}</h2>
                            <p class="text-pretty">{about}</p>
                            <div class="mt-2 pb-1.5">
                                <ActionPair>{accept} {decline}</ActionPair>
                            </div>
                        </div>
                        <p role="status" class="pb-2 font-medium text-pretty">
                            {move || is_answered.get().then(|| reply.get())}
                        </p>
                    </div>
                </section>
            }
        })
    }
}
