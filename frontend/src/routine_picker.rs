//! The list of exercises, from which the owner picks for a Routine: a tall sheet over the Workout
//! Plan or that Routine. What is picked is kept on the phone until the backend has it.

use crate::{
    app::Backend,
    components::{Icon, IconButton, SettingsGroup, SettingsSection},
    confirmation::{Confirmation, ConfirmationButton},
    exercises::{exercise_name, group_name},
    fuel_editor::focus,
    i18n::*,
    problem::ProblemCard,
    random_id::random_id,
    routine_page::OpenRoutine,
    sheet::Sheet,
    storage::storage,
};
use leptos::{html, prelude::*};
use mavie_rules::{Action, Exercise, ExerciseGroup, Routine, RoutineDraft, RoutineId};

const TITLE_ID: &str = "picker-title";
const DRAFT_KEY: &str = "routine_draft";

/// The one Routine for which the owner is picking, if any. The sheet is there as long as this is.
#[derive(Clone, Copy)]
pub struct Picking {
    draft: RwSignal<Option<RoutineDraft>>,
    backend: Backend,
}

impl Picking {
    /// Call it once: it keeps what is picked for as long as the app lives.
    pub fn new(backend: Backend, open_routine: OpenRoutine) -> Self {
        let kept = storage().and_then(|storage| storage.get_item(DRAFT_KEY).ok()?);
        let draft = RwSignal::new(kept.and_then(|kept| serde_json::from_str(&kept).ok()));
        let picking = Self { draft, backend };
        Effect::new(move |_| {
            let kept = draft.with(|draft| serde_json::to_string(draft.as_ref()?).ok());
            if let Some(storage) = storage() {
                _ = match kept {
                    Some(kept) => storage.set_item(DRAFT_KEY, &kept),
                    None => storage.remove_item(DRAFT_KEY),
                };
            }
        });
        // Another device may have changed the Routine. Once a screen shows what was picked, that is
        // done, and leads to the Routine.
        Effect::new(move |_| {
            backend.screen.with(|screen| {
                let (Some(screen), Some(old)) = (screen, draft.get_untracked()) else {
                    return;
                };
                let (id, is_changed) = (old.id(), old.is_changed());
                let new = screen.go_on_with(old.clone());
                if is_changed && new.is_none() {
                    open_routine.was_picked(id);
                }
                if new.as_ref() != Some(&old) {
                    draft.set(new);
                }
            });
        });
        picking
    }

    pub fn is_open(self) -> bool {
        self.draft.with(Option::is_some)
    }

    /// Whether something would be lost without it.
    pub fn is_changed(self) -> bool {
        self.draft
            .with(|draft| draft.as_ref().is_some_and(RoutineDraft::is_changed))
    }

    /// Begins a new Routine. `name` makes its name out of its letter.
    pub fn begin(self, name: impl Fn(&str) -> String) {
        let id = RoutineId(random_id());
        let screen = self.backend.screen;
        let draft = screen.with_untracked(|screen| Some(screen.as_ref()?.new_routine(id, name)));
        self.draft.set(draft);
    }

    pub fn extend(self, routine: &Routine) {
        self.draft.set(Some(RoutineDraft::extend(routine)));
    }

    /// Closes the sheet, and forgets what is picked.
    pub fn discard(self) {
        self.draft.set(None);
        self.backend.forget_failed_action();
    }

    fn count(self) -> usize {
        self.draft
            .with(|draft| draft.as_ref().map_or(0, RoutineDraft::count))
    }

    fn save(self) {
        match self.draft.get_untracked() {
            Some(draft) if draft.is_changed() => {
                self.backend.act(Action::WriteRoutine(draft.change()));
            }
            _ => self.discard(),
        }
    }
}

/// `is_open` is whether it is in its place, over the Workout Plan or a Routine.
#[component]
pub fn RoutinePicker(
    picking: Picking,
    is_open: Memo<bool>,
    backend: Backend,
    retry: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let dialog = NodeRef::<html::Div>::new();
    let cross = NodeRef::<html::Button>::new();
    let confirm_discard = RwSignal::new(false);
    Effect::new(move |_| {
        if !is_open.get() {
            confirm_discard.set(false);
        }
    });
    let on_close = Callback::new(move |()| {
        if untrack(|| picking.is_changed()) {
            confirm_discard.set(true);
        } else {
            picking.discard();
        }
    });
    let discard = move |_| {
        confirm_discard.set(false);
        picking.discard();
    };
    let keep_picking = Callback::new(move |()| {
        confirm_discard.set(false);
        if let Some(cross) = cross.get_untracked() {
            focus(&cross);
        }
    });
    let title = Signal::derive(move || match picking.count() {
        0 => t_string!(i18n, workout_plan.none_picked).to_owned(),
        1 => t_string!(i18n, workout_plan.one_picked).to_owned(),
        count => t_string!(i18n, workout_plan.picked, count),
    });
    let has_none = Memo::new(move |_| picking.count() == 0);
    let must_wait = Memo::new(move |_| busy.get() || screen.with(Option::is_none));
    let tick = move || {
        view! {
            <IconButton
                attr:disabled=has_none
                attr:aria-disabled=move || must_wait.get().to_string()
                class="bg-action text-on-action disabled:delay-0!"
                icon=Icon::Done
                label=t_string!(i18n, workout_plan.save)
                on_tap=move |_| {
                    if !must_wait.get_untracked() {
                        picking.save();
                    }
                }
            />
        }
    };
    view! {
        <Sheet
            is_open
            title_id=TITLE_ID
            title
            is_tall=true
            cross
            trailing=tick
            notice=move || view! { <ProblemCard problem busy retry /> }
            dialog
            is_busy=busy
            on_close
        >
            <ExerciseList picking />
        </Sheet>
        <Confirmation
            open=confirm_discard
            source=cross
            title=t_string!(i18n, workout_plan.discard)
            go_on_label=t_string!(i18n, workout_plan.keep_picking)
            on_go_on=keep_picking
        >
            <ConfirmationButton
                label=t_string!(i18n, workout_plan.discard_action)
                is_destructive=true
                on_tap=discard
            />
        </Confirmation>
    }
}

/// By muscle, all of it or one group alone.
#[component]
fn ExerciseList(picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
    let only = RwSignal::new(None::<ExerciseGroup>);
    let filter = move |label, group| {
        view! {
            <button
                class="pressable min-h-11 shrink-0 rounded-full bg-card px-4 font-medium -outline-offset-3 aria-pressed:bg-ink aria-pressed:text-sheet"
                aria-pressed=move || (only.get() == group).to_string()
                on:click=move |_| only.set(group)
            >
                {label}
            </button>
        }
    };
    let listed = || {
        let all = ExerciseGroup::ALL.iter().copied();
        all.filter(|group| *group != ExerciseGroup::Own)
    };
    let groups = move || {
        let all = listed();
        let shown = all.filter(|group| only.get().is_none_or(|only| only == *group));
        let section = move |group| {
            let all = Exercise::ALL.iter();
            let exercises = all.filter(move |it| it.group() == group).cloned();
            let row = move |exercise| view! { <ExerciseRow picking exercise /> };
            view! {
                <SettingsSection title=group_name(i18n, group)>
                    <SettingsGroup>{exercises.map(row).collect_view()}</SettingsGroup>
                </SettingsSection>
            }
        };
        shown.map(section).collect_view()
    };
    view! {
        // To the edges of the sheet, where what goes on is cut off.
        <div class="-mx-4 flex scrollbar-none touch-pan-x touch-pan-y gap-2 overflow-x-auto px-4">
            {filter(t_string!(i18n, workout_plan.all), None)}
            {listed()
                .map(|group| filter(group_name(i18n, group), Some(group)))
                .collect_view()}
        </div>
        <div class="grid grid-cols-1 gap-3">{groups}</div>
    }
}

/// One tap picks it, and another no longer does.
#[component]
fn ExerciseRow(picking: Picking, exercise: Exercise) -> impl IntoView {
    let i18n = use_i18n();
    let name = exercise_name(i18n, &exercise);
    let exercise = StoredValue::new(exercise);
    let is_picked = Memo::new(move |_| {
        let has = |draft: &RoutineDraft| exercise.with_value(|exercise| draft.has(exercise));
        picking.draft.with(|draft| draft.as_ref().is_some_and(has))
    });
    let toggle = move |_| {
        picking.draft.update(|draft| {
            if let Some(draft) = draft {
                exercise.with_value(|exercise| draft.toggle(exercise));
            }
        });
    };
    view! {
        <button
            class="group pressable-row list-row flex w-full items-center justify-between gap-3 text-left font-medium first:rounded-t-group last:rounded-b-group -outline-offset-3"
            aria-pressed=move || is_picked.get().to_string()
            on:click=toggle
        >
            <span class="min-w-0 wrap-anywhere">{name}</span>
            <span
                class="grid size-6.5 shrink-0 place-items-center rounded-full border-2 border-ink group-aria-pressed:bg-ink group-aria-pressed:text-sheet"
                aria-hidden="true"
            >
                <svg
                    class="size-4 fill-none stroke-current"
                    viewBox="0 0 24 24"
                    stroke-width="3"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d=move || if is_picked.get() { "M5 13l5 5L19 7" } else { "M12 5v14M5 12h14" } />
                </svg>
            </span>
        </button>
    }
}
