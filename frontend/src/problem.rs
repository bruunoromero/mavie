//! What can go wrong between the owner and the backend, and how the app says so.

use crate::{api::ApiError, components::QuietAction, i18n::*};
use leptos::prelude::*;
use leptos_i18n::I18nContext;

#[derive(Clone, Copy, PartialEq)]
pub enum Problem {
    /// There is no screen to show.
    NoScreen(ApiError),
    /// The screen shows that the last action was not saved.
    NotSaved,
    /// The account is still there.
    NotDeleted,
    /// There is no signal to finish the Workout with, so it goes on.
    CannotFinish,
    /// The last action no longer makes sense, and trying again won't help.
    TooLate,
    /// The Host invited their own address.
    InvitedThemselves,
    /// Another device changed the same thing, so the last action changed nothing.
    Overtaken,
}

impl Problem {
    /// What happened, and what comes next. Nothing about being signed out, because the
    /// sign-in takes the place of everything else then.
    pub fn words(self, i18n: I18nContext<Locale>) -> Option<(&'static str, &'static str)> {
        let words = match self {
            Self::NoScreen(ApiError::SignedOut | ApiError::Gone | ApiError::AnotherOwner) => {
                return None;
            }
            Self::NoScreen(ApiError::Offline) => (
                t_string!(i18n, offline.title),
                t_string!(i18n, offline.lead),
            ),
            Self::NoScreen(ApiError::Failed) => (
                t_string!(i18n, load_failed.title),
                t_string!(i18n, load_failed.lead),
            ),
            Self::NotSaved => (
                t_string!(i18n, save_failed.title),
                t_string!(i18n, save_failed.lead),
            ),
            Self::NotDeleted => (
                t_string!(i18n, account.not_deleted.title),
                t_string!(i18n, account.not_deleted.lead),
            ),
            Self::CannotFinish => (
                t_string!(i18n, workout.cannot_finish.title),
                t_string!(i18n, workout.cannot_finish.lead),
            ),
            Self::TooLate => (
                t_string!(i18n, fuel.too_late.title),
                t_string!(i18n, fuel.too_late.lead),
            ),
            Self::InvitedThemselves => (
                t_string!(i18n, invitations.own.title),
                t_string!(i18n, invitations.own.lead),
            ),
            Self::Overtaken => (
                t_string!(i18n, routine.overtaken.title),
                t_string!(i18n, routine.overtaken.lead),
            ),
        };
        Some(words)
    }
}

/// Above what scrolls in a page: in view also in a long list, or with the keyboard open.
#[component]
pub fn ProblemCard(
    #[prop(into)] problem: Signal<Option<Problem>>,
    #[prop(into)] busy: Signal<bool>,
    /// Loads the screen again.
    retry: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let problem = Memo::new(move |_| problem.get());
    let card = move || {
        let problem = problem.get()?;
        let (title, lead) = problem.words(i18n)?;
        let retry_view = matches!(problem, Problem::NoScreen(_)).then(|| {
            view! {
                <div class="max-w-28 shrink-0 text-tint">
                    <QuietAction
                        attr:aria-disabled=move || busy.get().to_string()
                        label=t_string!(i18n, retry)
                        on_tap=move |_| retry.run(())
                    />
                </div>
            }
        });
        Some(view! {
            <div class="mb-2 flex items-center justify-between gap-2 rounded-card bg-card py-2 pr-1.5 pl-4">
                <p class="text-small text-pretty">
                    <strong class="font-semibold">{title}</strong>
                    " "
                    {lead}
                </p>
                {retry_view}
            </div>
        })
    };
    view! {
        <div role="alert" class="relative z-10 shrink-0 px-5">
            {card}
        </div>
    }
}
