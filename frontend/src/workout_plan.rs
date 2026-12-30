//! The owner's Workout Plan, on a page of its own, and the row in the settings that leads there.

use crate::{
    app::Backend,
    components::{
        Dock, MainAction, SettingsAction, SettingsGroup, SettingsNav, SettingsRow, SettingsSection,
    },
    exercises::{amount_words, exercise_name},
    i18n::*,
    pages::Pages,
    routine_picker::Picking,
};
use leptos::prelude::*;
use mavie_rules::{Page, Routine, RoutineExercise};

fn routines(backend: Backend) -> Memo<Vec<Routine>> {
    let screen = backend.screen;
    Memo::new(move |_| {
        screen
            .with(|screen| screen.as_ref().map(|screen| screen.routines.clone()))
            .unwrap_or_default()
    })
}

/// The page.
#[component]
pub fn WorkoutPlan(backend: Backend, picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
    let routines = routines(backend);
    let begin = move |_| picking.begin(|letters| t_string!(i18n, workout_plan.name, letters));
    move || {
        let routines = routines.get();
        if routines.is_empty() {
            return view! {
                <p class="shrink-0 text-lead text-pretty">{t_string!(i18n, workout_plan.intro)}</p>
                <Dock>
                    <MainAction label=t_string!(i18n, workout_plan.make_first) on_tap=begin />
                </Dock>
            }
            .into_any();
        }
        let routines = routines.into_iter();
        view! {
            <div class="grid shrink-0 grid-cols-1 gap-3">
                {routines
                    .map(|routine| view! { <RoutineSection routine picking /> })
                    .collect_view()}
                <div class="mt-4">
                    <SettingsGroup>
                        <SettingsAction
                            label=t_string!(i18n, workout_plan.make_another)
                            is_tinted=true
                            on_tap=begin
                        />
                    </SettingsGroup>
                </div>
            </div>
        }
        .into_any()
    }
}

#[component]
fn RoutineSection(routine: Routine, picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
    let row = move |RoutineExercise { exercise, amount }| {
        let label = exercise_name(i18n, &exercise);
        view! { <SettingsRow label>{amount_words(i18n, amount)}</SettingsRow> }
    };
    let rows = routine.exercises.clone().into_iter().map(row);
    view! {
        <SettingsSection title=routine.name.clone()>
            <SettingsGroup>
                {rows.collect_view()}
                <SettingsAction
                    label=t_string!(i18n, workout_plan.add)
                    is_tinted=true
                    on_tap=move |_| picking.extend(&routine)
                />
            </SettingsGroup>
        </SettingsSection>
    }
}

/// The way to the page, with the names of the Routines.
#[component]
pub fn WorkoutPlanSetting(backend: Backend, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let routines = routines(backend);
    let names = Memo::new(move |_| {
        routines.with(|all| {
            let names: Vec<_> = all.iter().map(|it| it.name.as_str()).collect();
            names.join(", ")
        })
    });
    let label = t_string!(i18n, workout_plan.title);
    let on_tap = move |_| pages.open(Page::WorkoutPlan);
    let row = move || match names.get() {
        names if names.is_empty() => view! { <SettingsNav label on_tap /> }.into_any(),
        names => view! { <SettingsNav label on_tap>{names}</SettingsNav> }.into_any(),
    };
    view! {
        <div class="mt-4">
            <SettingsGroup>{row}</SettingsGroup>
        </div>
    }
}
