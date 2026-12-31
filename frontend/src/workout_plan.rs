//! The owner's Workout Plan, on a page of its own.

use crate::{
    app::Backend,
    components::{Dock, MainAction, SettingsAction, SettingsGroup, SettingsNav, SettingsSection},
    exercises::exercise_name,
    i18n::*,
    routine_page::OpenRoutine,
    routine_picker::Picking,
};
use leptos::prelude::*;
use mavie_rules::Routine;

/// Those that take turns, and the tiny ones.
fn routines(backend: Backend) -> Memo<(Vec<Routine>, Vec<Routine>)> {
    let screen = backend.screen;
    Memo::new(move |_| {
        let routines = screen.with(|screen| Some(screen.as_ref()?.routines.clone()));
        let routines = routines.unwrap_or_default().into_iter();
        routines.partition(|it| !it.is_tiny)
    })
}

/// The page.
#[component]
pub fn WorkoutPlan(backend: Backend, picking: Picking, open_routine: OpenRoutine) -> impl IntoView {
    let i18n = use_i18n();
    let routines = routines(backend);
    let begin = move |_| picking.begin(|letters| t_string!(i18n, workout_plan.name, letters));
    move || {
        let (routines, tiny) = routines.get();
        let row = move |Routine {
                            id,
                            name,
                            exercises,
                            ..
                        }: Routine| {
            let names = exercises.iter().map(|it| exercise_name(i18n, &it.exercise));
            let names = names.collect::<Vec<_>>().join(", ");
            view! {
                <SettingsNav label=name on_tap=move |_| open_routine.open(id)>
                    {names}
                </SettingsNav>
            }
        };
        let tiny = (!tiny.is_empty()).then(|| {
            view! {
                <div class="shrink-0">
                    <SettingsSection title=t_string!(i18n, workout_plan.tiny)>
                        <SettingsGroup>{tiny.into_iter().map(row).collect_view()}</SettingsGroup>
                    </SettingsSection>
                </div>
            }
        });
        if routines.is_empty() {
            return view! {
                <p class="shrink-0 text-lead text-pretty">{t_string!(i18n, workout_plan.intro)}</p>
                {tiny}
                <Dock>
                    <MainAction label=t_string!(i18n, workout_plan.make_first) on_tap=begin />
                </Dock>
            }
            .into_any();
        }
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
            {tiny}
        }
        .into_any()
    }
}
