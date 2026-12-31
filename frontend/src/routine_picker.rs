//! The list of exercises, from which the owner picks for a Routine: a tall sheet over the Workout
//! Plan or that Routine. What is picked is kept on the phone until the backend has it, and so is
//! what is typed to find an exercise or to name a new one.

use crate::{
    app::Backend,
    components::{Icon, IconButton, SettingsAction, SettingsGroup, SettingsSection, TICK},
    confirmation::{Confirmation, ConfirmationButton},
    exercises::{exercise_name, group_name},
    fuel_editor::{focus, focus_unless_typing},
    i18n::*,
    movement_place::PlaceControl,
    problem::ProblemCard,
    random_id::random_id,
    routine_page::OpenRoutine,
    sheet::Sheet,
    storage::{read, remove, write},
};
use leptos::{html, prelude::*, wasm_bindgen::JsCast};
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Exercise, ExerciseGroup, ExerciseSearch, MovementPlace, NewExercise, Routine,
    RoutineDraft, RoutineId,
};

const TITLE_ID: &str = "picker-title";
const DRAFT_KEY: &str = "routine_draft";
const TYPED_KEY: &str = "exercise_search";

/// The one Routine for which the owner is picking, if any. The sheet is there as long as this is.
#[derive(Clone, Copy)]
pub struct Picking {
    draft: RwSignal<Option<RoutineDraft>>,
    /// In the search field.
    typed: RwSignal<String>,
    /// The owner's own, also while the screen is loaded again.
    own: Memo<Vec<Exercise>>,
    search: Memo<Option<ExerciseSearch>>,
    /// What was typed for a new one that is being saved.
    creating: StoredValue<Option<String>>,
    /// A new one has just been picked. It is the first of the list.
    created: Trigger,
    backend: Backend,
}

impl Picking {
    /// Call it once: it keeps what is picked for as long as the app lives.
    pub fn new(backend: Backend, i18n: I18nContext<Locale>, open_routine: OpenRoutine) -> Self {
        let draft = read(DRAFT_KEY).and_then(|kept| serde_json::from_str(&kept).ok());
        let draft = RwSignal::new(draft);
        let typed = RwSignal::new(read(TYPED_KEY).unwrap_or_default());
        let own = Memo::new(move |before: Option<&Vec<Exercise>>| {
            let own = backend
                .screen
                .with(|screen| Some(screen.as_ref()?.own_exercises.clone()));
            own.or_else(|| before.cloned()).unwrap_or_default()
        });
        let name = move |exercise: &Exercise| exercise_name(i18n, exercise).into_owned();
        let search = Memo::new(move |_| {
            typed.with(|typed| own.with(|own| ExerciseSearch::new(typed, own, name)))
        });
        let picking = Self {
            draft,
            typed,
            own,
            search,
            creating: StoredValue::new(None),
            created: Trigger::new(),
            backend,
        };
        Effect::new(move |_| {
            let draft = draft.with(|draft| serde_json::to_string(draft.as_ref()?).ok());
            keep(DRAFT_KEY, draft);
        });
        Effect::new(move |_| keep(TYPED_KEY, Some(typed.get()).filter(|it| !it.is_empty())));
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
                    picking.forget_search();
                    open_routine.was_picked(id);
                }
                if new.as_ref() != Some(&old) {
                    draft.set(new);
                }
            });
        });
        Effect::new(move |_| {
            backend.screen.with(|screen| {
                if let Some(screen) = screen
                    && let Some(name) = picking.creating.try_update_value(Option::take).flatten()
                    && let Some(exercise) = screen.own_exercise(&name)
                {
                    picking.pick_created(&name, exercise);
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

    /// Closes the sheet, and forgets what is picked. What is typed stays.
    pub fn close(self) {
        self.draft.set(None);
        self.backend.forget_failed_action();
    }

    fn discard(self) {
        self.close();
        self.forget_search();
    }

    /// The search is over, but a name that nothing has waits in the field.
    fn forget_search(self) {
        let is_name = |search: &Option<ExerciseSearch>| {
            search.as_ref().is_some_and(ExerciseSearch::finds_nothing)
        };
        if !self.search.with_untracked(is_name) {
            self.typed.set(String::new());
        }
    }

    fn create(self) {
        let name = self.typed.get_untracked();
        self.creating.set_value(Some(name.clone()));
        self.backend.act(Action::CreateExercise(name));
    }

    fn pick_created(self, name: &str, exercise: &Exercise) {
        self.draft.update(|draft| {
            if let Some(draft) = draft
                && !draft.has(exercise)
            {
                draft.toggle(exercise);
            }
        });
        // The owner may have gone on typing.
        if self.typed.with_untracked(|typed| typed == name) {
            self.typed.set(String::new());
            self.created.notify();
        }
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

fn keep(key: &str, value: Option<String>) {
    match value {
        Some(value) => write(key, &value),
        None => remove(key),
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
            foot=move || view! { <SearchField picking /> }
            dialog
            is_busy=busy
            asks_first=Signal::derive(move || picking.is_changed())
            on_close
        >
            <ExerciseList picking must_wait />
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

/// Finds while the owner types, in all groups.
#[component]
fn SearchField(picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
    let typed = picking.typed;
    let input = NodeRef::<html::Input>::new();
    let is_empty = Memo::new(move |_| typed.with(String::is_empty));
    let focus_input = move || {
        if let Some(input) = input.get_untracked() {
            focus(&input);
        }
    };
    // A name stands as it was typed. Leptos doesn't know this attribute.
    Effect::new(move |_| {
        if let Some(input) = input.get() {
            _ = input.set_attribute("autocorrect", "off");
        }
    });
    // Nothing else is ever set from here, which would disturb dictation.
    Effect::new(move |_| {
        if is_empty.get()
            && let Some(input) = input.get()
        {
            input.set_value("");
        }
    });
    let is_typing = move || {
        let active = document().active_element();
        input
            .get_untracked()
            .is_some_and(|input| active.is_some_and(|it| it.is_same_node(Some(&input))))
    };
    view! {
        <div
            class="glass flex min-h-12.5 cursor-text items-center gap-2.5 rounded-full border-2 border-transparent pl-4 focus-within:border-tint"
            // An iPhone would push the whole app up, to where the field is before the sheet makes
            // room for the keyboard.
            on:mousedown=move |event| {
                if !is_typing() {
                    event.prevent_default();
                    focus_input();
                }
            }
        >
            <svg
                class="size-5 shrink-0 fill-none stroke-current"
                viewBox="0 0 24 24"
                stroke-width="2.4"
                stroke-linecap="round"
                aria-hidden="true"
            >
                <path d="M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14M16 16l5 5" />
            </svg>
            <input
                node_ref=input
                type="text"
                role="searchbox"
                class="min-h-11.5 min-w-0 flex-1 bg-transparent text-body outline-none placeholder:text-ink/75"
                aria-label=t_string!(i18n, workout_plan.search_label)
                placeholder=t_string!(i18n, workout_plan.search)
                enterkeyhint="search"
                autocomplete="off"
                spellcheck="false"
                prop:value=typed.get_untracked()
                on:input=move |event| typed.set(event_target_value(&event))
                on:keydown=move |event| {
                    // Its results are there already, so it only puts the keyboard away.
                    if event.key() == "Enter" && let Some(input) = input.get_untracked() {
                        _ = input.blur();
                    }
                }
            />
            <Show when=move || !is_empty.get()>
                <IconButton
                    icon=Icon::Clear
                    label=t_string!(i18n, workout_plan.clear_search)
                    on_tap=move |_| {
                        typed.set(String::new());
                        focus_input();
                    }
                    // The keyboard stays.
                    on:mousedown=move |event| {
                        event.prevent_default();
                        event.stop_propagation();
                    }
                />
            </Show>
        </div>
    }
}

/// By muscle, all of it or one group alone, or what the search finds.
#[component]
fn ExerciseList(picking: Picking, must_wait: Memo<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let only = RwSignal::new(None::<ExerciseGroup>);
    let list = NodeRef::<html::Div>::new();
    // What is found first is in sight.
    Effect::new(move |was: Option<()>| {
        picking.typed.track();
        if was.is_some()
            && let Some(scrolls) = list.get_untracked().and_then(|it| it.parent_element())
        {
            scrolls.set_scroll_top(0);
        }
    });
    Effect::new(move |was: Option<()>| {
        picking.created.track();
        if was.is_some() {
            only.set(None);
            request_animation_frame(move || {
                let first = list
                    .get_untracked()
                    .and_then(|it| it.query_selector("[data-exercise]").ok()?);
                if let Some(first) = first {
                    focus_unless_typing(first.unchecked_ref());
                }
            });
        }
    });
    let content = move || match picking.search.get() {
        Some(search) => view! { <Found search picking must_wait /> }.into_any(),
        None => view! { <AllExercises only picking /> }.into_any(),
    };
    let is_too_long = Memo::new(move |_| {
        let new = picking.search.with(|search| search.as_ref()?.new.clone());
        new == Some(NewExercise::TooLong)
    });
    view! {
        <div node_ref=list>
            <p role="status" class="px-inset text-small text-pretty not-empty:pt-2">
                {move || is_too_long.get().then(|| t_string!(i18n, workout_plan.too_long))}
            </p>
            {content}
        </div>
    }
}

#[component]
fn AllExercises(only: RwSignal<Option<ExerciseGroup>>, picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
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
    // Both stay as they were while the sheet is on its way out.
    let exercises = Memo::new(move |was: Option<&Vec<Exercise>>| {
        let shown = |draft: &RoutineDraft| picking.own.with(|own| draft.shown(own));
        let shown = picking.draft.with(|draft| draft.as_ref().map(shown));
        shown.or_else(|| was.cloned()).unwrap_or_default()
    });
    let place = Memo::new(move |was: Option<&MovementPlace>| {
        let place = picking
            .draft
            .with(|draft| draft.as_ref().map(RoutineDraft::place));
        place.or_else(|| was.copied()).unwrap_or_default()
    });
    let groups = Memo::new(move |_| {
        let has_any = |group: &&ExerciseGroup| {
            exercises.with(|all| all.iter().any(|it| it.group() == **group))
        };
        let groups = ExerciseGroup::ALL.iter().filter(has_any);
        groups.copied().collect::<Vec<_>>()
    });
    Effect::new(move |_| {
        let is_gone = |only| groups.with(|groups| !groups.contains(&only));
        if only.get().is_some_and(is_gone) {
            only.set(None);
        }
    });
    let filters = move || {
        let shown = groups.get().into_iter();
        let shown = shown.map(|group| filter(group_name(i18n, group), Some(group)));
        shown.collect_view()
    };
    let shown = move || {
        let only = only.get();
        let mut shown = exercises.get();
        shown.retain(|it| only.is_none_or(|only| it.group() == only));
        view! { <ByGroup exercises=shown picking /> }
    };
    let choose_place = move |place| {
        picking.draft.update(|draft| {
            if let Some(draft) = draft {
                draft.choose_place(place);
            }
        });
    };
    view! {
        <div class="pb-3">
            <PlaceControl place on_choose=choose_place />
        </div>
        // To the edges of the sheet, where what goes on is cut off.
        <div class="-mx-4 flex scrollbar-none touch-pan-x touch-pan-y gap-2 overflow-x-auto px-4">
            {filter(t_string!(i18n, workout_plan.all), None)} {filters}
        </div>
        {shown}
    }
}

/// What the search finds, and the way to add what isn't there.
#[component]
fn Found(search: ExerciseSearch, picking: Picking, must_wait: Memo<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let create = move |_| {
        if !must_wait.get_untracked() {
            picking.create();
        }
    };
    let new = match search.new {
        Some(NewExercise::Named(name)) => Some(view! {
            <div class="mt-3">
                <SettingsSection title=t_string!(i18n, workout_plan.not_listed)>
                    <SettingsGroup>
                        <SettingsAction
                            attr:aria-disabled=move || must_wait.get().to_string()
                            label=t_string!(i18n, workout_plan.create, name)
                            is_tinted=true
                            on_tap=create
                        />
                    </SettingsGroup>
                </SettingsSection>
            </div>
        }),
        Some(NewExercise::TooLong) | None => None,
    };
    view! {
        <ByGroup exercises=search.found picking />
        {new}
    }
}

/// Each group that has any of them, with its name.
#[component]
fn ByGroup(exercises: Vec<Exercise>, picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
    let section = move |&group| {
        let of_group = exercises.iter().filter(|it| it.group() == group);
        let rows = of_group.cloned();
        let rows: Vec<_> = rows
            .map(|exercise| view! { <ExerciseRow picking exercise /> })
            .collect();
        (!rows.is_empty()).then(|| {
            view! {
                <SettingsSection title=group_name(i18n, group)>
                    <SettingsGroup>{rows}</SettingsGroup>
                </SettingsSection>
            }
        })
    };
    let sections = ExerciseGroup::ALL.iter().map(section).collect_view();
    view! { <div class="grid grid-cols-1 gap-3">{sections}</div> }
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
            data-exercise=""
            aria-pressed=move || is_picked.get().to_string()
            on:click=toggle
        >
            <span class="min-w-0 wrap-anywhere hyphens-auto">{name}</span>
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
                    <path d=move || if is_picked.get() { TICK } else { "M12 5v14M5 12h14" } />
                </svg>
            </span>
        </button>
    }
}
