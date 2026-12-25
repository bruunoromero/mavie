//! What the home asks about today's meals, once it is time, and the way there from its foot.
//! [`Page::Meals`] shows the home with this in place of what else it says.

use crate::{
    app::Backend,
    components::{ActionPair, Choice, Choices, QuietAction},
    i18n::*,
    motion::Pose,
    pages::Pages,
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, MealAnswer, MealView, Page, WayToMeals};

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

/// The answers, or what can be done after one.
#[component]
pub fn MealAnswers(
    view: MealView,
    backend: Backend,
    is_changing: RwSignal<bool>,
    pages: Pages,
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
    let back = move || {
        let on_tap = move |_| pages.open(Page::Home);
        view! { <QuietAction label=t_string!(i18n, meals.back) on_tap /> }
    };
    if view == MealView::Question {
        let way_out = if is_changing.get_untracked() {
            let on_tap = move |_| keep();
            view! { <QuietAction label=t_string!(i18n, meals.keep) on_tap /> }.into_any()
        } else {
            back().into_any()
        };
        return view! {
            <Choices>
                {choice(t_string!(i18n, meals.yes), MealAnswer::Yes)}
                {choice(t_string!(i18n, meals.kind_of), MealAnswer::KindOf)}
                {choice(t_string!(i18n, meals.no), MealAnswer::No)}
            </Choices>
            {way_out}
        }
        .into_any();
    }
    let change = move |_| is_changing.set(true);
    view! {
        <ActionPair>
            <QuietAction label=t_string!(i18n, meals.change) disabled=busy on_tap=change />
            {back()}
        </ActionPair>
    }
    .into_any()
}

/// The way to it from the foot of the home, without a push.
#[component]
pub fn WayToMealsButton(
    way: WayToMeals,
    is_changing: RwSignal<bool>,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let (label, class) = match way {
        WayToMeals::Answer => (t_string!(i18n, meals.way_in), WAY_IN),
        WayToMeals::Change => (t_string!(i18n, meals.way_to_change), WAY_IN_SMALL),
    };
    let on_tap = move |_| {
        pages.open(Page::Meals);
        is_changing.set(way == WayToMeals::Change);
    };
    view! {
        <button class=class on:click=on_tap>
            {label}
        </button>
    }
}

const WAY_IN: &str = "pressable min-h-11 rounded-action py-1.5 text-left font-medium text-pretty";
const WAY_IN_SMALL: &str =
    "pressable min-h-11 rounded-action py-1.5 text-left text-small text-pretty opacity-85";
