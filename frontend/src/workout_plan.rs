//! The owner's Workout Plan, on a page of its own, and the row in the settings that leads there.

use crate::{
    app::Backend,
    components::{Dock, MainAction, SettingsAction, SettingsGroup, SettingsNav, SettingsSection},
    exercises::exercise_name,
    i18n::*,
    pages::Pages,
    routine_page::OpenRoutine,
    routine_picker::Picking,
};
use leptos::prelude::*;
use mavie_rules::{Page, Routine};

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
pub fn WorkoutPlan(backend: Backend, picking: Picking, open_routine: OpenRoutine) -> impl IntoView {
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
        let row = move |Routine {
                            id,
                            name,
                            exercises,
                        }: Routine| {
            let names = exercises.iter().map(|it| exercise_name(i18n, &it.exercise));
            let names = names.collect::<Vec<_>>().join(", ");
            view! {
                <SettingsNav label=name on_tap=move |_| open_routine.open(id)>
                    {names}
                </SettingsNav>
            }
        };
        view! {
            <div class="shrink-0">
                <SettingsSection title=t_string!(i18n, workout_plan.routines)>
                    <SettingsGroup>
                        {routines.into_iter().map(row).collect_view()}
                        <SettingsAction
                            label=t_string!(i18n, workout_plan.make_another)
                            is_tinted=true
                            on_tap=begin
                        />
                    </SettingsGroup>
                </SettingsSection>
            </div>
        }
        .into_any()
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
