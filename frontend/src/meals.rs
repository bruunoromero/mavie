//! What the home asks about today's meals, once it is time: a half sheet, opened from the habit
//! dock or a tapped push.

use crate::{
    app::Backend,
    components::{ActionPair, Choice, Choices, Message, QuietAction},
    i18n::*,
    motion::Pose,
    pages::Pages,
    sheet::{Sheet, focus_first},
};
use leptos::{html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{Action, MealAnswer, MealView, Page, WayToMeals};

const MEALS_TITLE_ID: &str = "meals-sheet-title";

/// Title and lead.
pub fn words(i18n: I18nContext<Locale>, view: MealView) -> (&'static str, Option<&'static str>) {
    let lead = match view {
        MealView::Question => return (t_string!(i18n, meals.ask), None),
        MealView::Thanks => {
            let lead = t_string!(i18n, meals.thanks_lead);
            return (t_string!(i18n, meals.thanks), Some(lead));
        }
        MealView::CountsByDay => return (t_string!(i18n, meals.counts), None),
        MealView::Counts => t_string!(i18n, meals.counts_lead),
        MealView::CountsAndGoodNight => t_string!(i18n, meals.good_night_lead),
    };
    (t_string!(i18n, meals.counts), Some(lead))
}

/// Mavie is up for it, also when they sleep on the home.
pub fn pose(view: MealView) -> Pose {
    match view {
        MealView::Question => Pose::Sitting,
        MealView::Counts | MealView::CountsByDay | MealView::CountsAndGoodNight => Pose::ArmsUp,
        MealView::Thanks => Pose::Standing,
    }
}

/// Whether the owner wants to answer again. Another answer ends it, and so do leaving the page and
/// a tapped push. An answer that wasn't saved doesn't.
pub fn changing(backend: Backend, pages: Pages) -> RwSignal<bool> {
    let is_changing = RwSignal::new(false);
    // While the screen is loaded again, what it said before still counts.
    let answer = Memo::new(move |before: Option<&Option<MealAnswer>>| {
        backend.screen.with(|screen| match screen {
            Some(screen) => screen.meal_answer,
            None => before.copied().flatten(),
        })
    });
    Effect::new(move |_| {
        // Tracking alone would never compute it, and so never notice another one.
        _ = answer.get();
        pages.tapped.track();
        is_changing.set(false);
    });
    Effect::new(move |_| {
        if pages.current() != Page::Meals {
            is_changing.set(false);
        }
    });
    is_changing
}

/// The half sheet for the Meal Question, with Mavie in view above it.
#[component]
pub fn MealsSheet(
    view: Memo<Option<MealView>>,
    backend: Backend,
    is_changing: RwSignal<bool>,
    pages: Pages,
) -> impl IntoView {
    let dialog = NodeRef::<html::Div>::new();
    let is_open = Memo::new(move |_| view.with(Option::is_some));
    let on_close = Callback::new(move |()| pages.open(Page::Home));
    view! {
        <Sheet is_open title_id=MEALS_TITLE_ID dialog is_busy=backend.busy on_close>
            <Meals view backend is_changing dialog on_close />
        </Sheet>
    }
}

/// What VoiceOver says by itself inside the half sheet when the view transitions.
#[derive(Clone, Default, PartialEq)]
struct Spoken {
    first: Option<MealView>,
    is_new: bool,
    words: Option<String>,
}

#[component]
fn Meals(
    view: Memo<Option<MealView>>,
    backend: Backend,
    is_changing: RwSignal<bool>,
    dialog: NodeRef<html::Div>,
    on_close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let shown_view = Memo::new(move |_| {
        let current = view.get()?;
        Some(if is_changing.get() {
            MealView::Question
        } else {
            current
        })
    });
    // Another view swaps the controls under the finger.
    Effect::new(move |before: Option<Option<MealView>>| {
        let shown = shown_view.get();
        if before.is_some_and(|before| before != shown)
            && shown.is_some()
            && let Some(dialog) = dialog.get_untracked()
        {
            focus_first(dialog);
        }
        shown
    });
    let spoken = Memo::new(move |before: Option<&Spoken>| {
        let Some(shown) = shown_view.get() else {
            return Spoken {
                words: None,
                ..before.cloned().unwrap_or_default()
            };
        };
        let first = before.and_then(|it| it.first).unwrap_or(shown);
        let is_new = before.is_some_and(|it| it.is_new) || first != shown;
        let has_problem = backend.problem.get().is_some();
        let words = (is_new && !has_problem).then(|| match words(i18n, shown) {
            (title, Some(lead)) => format!("{title} {lead}"),
            (title, None) => title.to_owned(),
        });
        Spoken {
            first: Some(first),
            is_new,
            words,
        }
    });
    let content = move || {
        let shown = shown_view.get()?;
        let trouble = backend
            .problem
            .get()
            .and_then(|problem| problem.words(i18n));
        let is_alert = trouble.is_some();
        let (title, lead) = match trouble {
            Some((title, lead)) => (title, Some(lead)),
            None => words(i18n, shown),
        };
        Some(view! {
            <Message
                title=view! { <span id=MEALS_TITLE_ID>{title}</span> }
                lead=lead.map(IntoAny::into_any)
                is_alert
            >
                <MealAnswers view=shown backend is_changing on_close />
            </Message>
        })
    };

    view! {
        <p role="status" class="sr-only">
            {move || spoken.get().words}
        </p>
        {content}
    }
}

/// The answers, or what can be done after one.
#[component]
fn MealAnswers(
    view: MealView,
    backend: Backend,
    is_changing: RwSignal<bool>,
    on_close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let given = move || {
        let screen = backend.screen;
        screen.with_untracked(|screen| Some((screen.as_ref()?.day, screen.as_ref()?.meal_answer)))
    };
    // What wasn't saved was about another answer, which the owner no longer wants.
    let keep = move || {
        backend.forget_failed_action();
        is_changing.set(false);
    };
    let choice = move |label: &'static str, answer| {
        let on_tap = move |_| match given() {
            Some((_, Some(before))) if before == answer => keep(),
            Some((day, _)) => backend.act(Action::AnswerMeals { day, answer }),
            None => {}
        };
        view! { <Choice label detail=() disabled=busy on_tap /> }
    };
    if view == MealView::Question {
        return view! {
            <Choices>
                {choice(t_string!(i18n, meals.yes), MealAnswer::Yes)}
                {choice(t_string!(i18n, meals.kind_of), MealAnswer::KindOf)}
                {choice(t_string!(i18n, meals.no), MealAnswer::No)}
            </Choices>
        }
        .into_any();
    }
    let change = move |_| is_changing.set(true);
    let done = move |_| on_close.run(());
    view! {
        <ActionPair>
            <QuietAction label=t_string!(i18n, meals.change) disabled=busy on_tap=change />
            <QuietAction label=t_string!(i18n, meals.done) disabled=busy on_tap=done />
        </ActionPair>
    }
    .into_any()
}

/// The way to the Meal Question from the habit dock, without a push.
#[component]
pub fn WayToMealsButton(
    way: WayToMeals,
    is_changing: RwSignal<bool>,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let is_open = way == WayToMeals::Answer;
    let (title, subtitle, button_class, badge_class) = if is_open {
        (
            t_string!(i18n, meals.ask_short),
            t_string!(i18n, meals.tap_to_tell),
            "pressable flex min-h-14 w-full min-w-0 items-center gap-2.5 rounded-card border border-line bg-card px-3 py-1.5 text-left",
            "grid size-8 shrink-0 place-items-center rounded-full bg-tint-soft text-tint",
        )
    } else {
        (
            t_string!(i18n, meals.title),
            t_string!(i18n, meals.change_short),
            "pressable flex min-h-14 w-full min-w-0 items-center gap-2.5 rounded-card bg-card px-3 py-1.5 text-left",
            "grid size-8 shrink-0 place-items-center rounded-full bg-sheet text-ink/80",
        )
    };
    let on_tap = move |_| {
        pages.open(Page::Meals);
        is_changing.set(way == WayToMeals::Change);
    };
    view! {
        <button class=button_class on:click=on_tap>
            <span class=badge_class aria-hidden="true">
                <svg
                    class="size-4.5 fill-none stroke-current"
                    viewBox="0 0 24 24"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d="M4 12h16a8 8 0 0 1-16 0z" />
                    <path d="M7 12c0-2 1-3 2-3.5M12 12c0-2.5 1-3.5 1.5-4.5M17 12c0-2-.5-3-1.5-3.5" opacity="0.7" />
                    <path d="M8 20h8" />
                </svg>
            </span>
            <span class="min-w-0">
                <span class=if is_open {
                    "block text-body leading-tight font-semibold wrap-anywhere"
                } else {
                    "block text-body leading-tight font-medium wrap-anywhere"
                }>
                    {title}
                </span>
                " "
                <span class="mt-0.5 block text-small leading-tight wrap-anywhere opacity-75">
                    {subtitle}
                </span>
            </span>
        </button>
    }
}
