//! One Routine of the Workout Plan and, on a page of their own, the numbers of an exercise in it.

use crate::{
    app::Backend,
    components::{
        BarButton, Icon, IconButton, QuietAction, SettingsAction, SettingsFooter, SettingsGroup,
        SettingsNav, SettingsSection,
    },
    confirmation::{Confirmation, ConfirmationButton},
    exercises::{amount_words, exercise_name, part_name},
    fuel_editor::{focus, focus_unless_typing},
    i18n::*,
    movement_place::PlaceControl,
    page_gestures::PageGestures,
    pages::{Pages, leave_field},
    reorder::ExerciseOrder,
    routine_picker::Picking,
    setting_fields::{Changes, FieldRow, SwitchRow},
    storage::{read, write},
};
use leptos::{ev::MouseEvent, html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Amount, AmountPart, Exercise, Page, Routine, RoutineExercise, RoutineId, Step,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const KEPT_KEY: &str = "open_routine";

/// The Routine whose page is open, or was last, and what the owner does with it.
#[derive(Clone, Copy)]
pub struct OpenRoutine {
    kept: RwSignal<Kept>,
    is_editing: RwSignal<bool>,
    changes: Changes,
    pages: Pages,
}

/// What stays on the phone, because the address only names the page.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
struct Kept {
    routine: Option<RoutineId>,
    exercise: Option<Exercise>,
    /// A name that isn't saved yet, and whose it is.
    typed: Option<(RoutineId, String)>,
}

impl OpenRoutine {
    /// Call it once: it keeps what is typed for as long as the app lives.
    pub fn new(backend: Backend, changes: Changes, pages: Pages) -> Self {
        let kept: Option<Kept> = read(KEPT_KEY).and_then(|kept| serde_json::from_str(&kept).ok());
        let kept = kept.unwrap_or_default();
        let is_editing =
            kept.routine.is_some() && kept.routine == kept.typed.as_ref().map(|it| it.0);
        let open = Self {
            kept: RwSignal::new(kept),
            is_editing: RwSignal::new(is_editing),
            changes,
            pages,
        };
        Effect::new(move |_| {
            if let Ok(kept) = open.kept.with(serde_json::to_string) {
                write(KEPT_KEY, &kept);
            }
        });
        // A name is only given up once a screen shows it, or that its Routine is gone.
        Effect::new(move |_| {
            let is_settled = backend.screen.with(|screen| {
                let (id, name) = open.kept.with_untracked(|kept| kept.typed.clone())?;
                let routine = screen.as_ref()?.routine(id);
                Some(routine.is_none_or(|it| it.name == name.trim()))
            });
            if is_settled == Some(true) {
                open.kept.update(|kept| kept.typed = None);
            }
        });
        // Nothing is left to show, whoever took it away.
        Effect::new(move |_| {
            let is_gone = match pages.current() {
                Page::Routine => open.routine().is_none(),
                Page::RoutineExercise => open.amount().is_none(),
                _ => false,
            };
            if !is_gone || backend.screen.with(Option::is_none) {
                return;
            }
            if pages.lies_over_home() {
                pages.replace(Page::WorkoutPlan);
            } else {
                pages.close();
            }
        });
        open
    }

    pub fn open(self, id: RoutineId) {
        self.is_editing.set(false);
        self.kept.update(|kept| kept.routine = Some(id));
        self.pages.open(Page::Routine);
    }

    /// A Routine was just saved from the list of exercises.
    pub fn was_picked(self, id: RoutineId) {
        if self.pages.current() == Page::WorkoutPlan {
            self.open(id);
        }
    }

    fn open_exercise(self, exercise: Exercise) {
        self.kept.update(|kept| kept.exercise = Some(exercise));
        self.pages.open(Page::RoutineExercise);
    }

    /// With what isn't saved yet.
    pub fn routine(self) -> Option<Routine> {
        self.changes.routine(self.kept.with(|kept| kept.routine)?)
    }

    pub fn name(self) -> String {
        self.routine().map(|it| it.name).unwrap_or_default()
    }

    pub fn exercise_name(self, i18n: I18nContext<Locale>) -> String {
        let exercise = self.exercise();
        exercise.map_or(String::new(), |it| exercise_name(i18n, &it).to_string())
    }

    fn exercise(self) -> Option<Exercise> {
        self.kept.with(|kept| kept.exercise.clone())
    }

    /// Of the exercise whose page is open.
    fn amount(self) -> Option<Amount> {
        let exercise = self.exercise()?;
        let all = self.routine()?.exercises;
        let exercise = all.into_iter().find(|it| it.exercise == exercise)?;
        Some(exercise.amount)
    }

    /// Changes the Routine from what is there now.
    pub fn change(self, change: impl FnOnce(&Routine) -> Routine) {
        if let Some(before) = untrack(|| self.routine()) {
            let after = change(&before);
            if after != before {
                self.changes.change_routine(before, after);
            }
        }
    }

    fn delete(self) {
        if let Some(routine) = untrack(|| self.routine()) {
            self.changes.want_action(Action::DeleteRoutine(routine));
        }
    }

    fn step(self, part: AmountPart, step: Step) {
        let exercise = untrack(|| self.exercise());
        let next = untrack(|| self.amount()).and_then(|it| it.step(part, step));
        if let (Some(exercise), Some(next)) = (exercise, next) {
            self.change(|routine| routine.with_amount(&exercise, next));
        }
    }

    fn typed(self) -> Option<String> {
        self.kept.with(|kept| {
            let (id, name) = kept.typed.as_ref()?;
            (Some(*id) == kept.routine).then(|| name.clone())
        })
    }

    fn set_typed(self, name: Option<String>) {
        self.kept.update(|kept| kept.typed = kept.routine.zip(name));
    }
}

/// Stays as it was while its page is on its way out.
fn last_shown<T: Clone + PartialEq + Send + Sync + 'static>(
    now: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<Option<T>> {
    Memo::new(move |was: Option<&Option<T>>| now().or_else(|| was.cloned().flatten()))
}

/// "Editar" in the bar, and what completes it.
#[component]
pub fn EditRoutine(open_routine: OpenRoutine) -> impl IntoView {
    let i18n = use_i18n();
    let is_editing = open_routine.is_editing;
    let button = NodeRef::<html::Button>::new();
    let switch = move |_| {
        // Its name is saved with that.
        leave_field();
        is_editing.update(|is| *is = !*is);
        request_animation_frame(move || {
            if let Some(button) = button.try_get_untracked().flatten() {
                focus_unless_typing(&button);
            }
        });
    };
    move || {
        if is_editing.get() {
            view! {
                <IconButton
                    class="bg-action text-on-action"
                    icon=Icon::Done
                    on_tap=switch
                    label=t_string!(i18n, routine.done)
                    {..}
                    node_ref=button
                />
            }
            .into_any()
        } else {
            view! {
                <BarButton
                    on_tap=switch
                    label=t_string!(i18n, routine.edit)
                    {..}
                    node_ref=button
                />
            }
            .into_any()
        }
    }
}

/// The page of a Routine: its exercises with their numbers, or what "Editar" changes.
#[component]
pub fn RoutinePage(open_routine: OpenRoutine, picking: Picking) -> impl IntoView {
    let i18n = use_i18n();
    let routine = last_shown(move || open_routine.routine());
    let exercises = move || {
        let row = move |RoutineExercise { exercise, amount }| {
            view! {
                <SettingsNav
                    label=exercise_name(i18n, &exercise)
                    on_tap=move |_| open_routine.open_exercise(exercise.clone())
                >
                    {amount_words(i18n, amount)}
                </SettingsNav>
            }
        };
        let all = routine.get().map(|it| it.exercises).unwrap_or_default();
        all.into_iter().map(row).collect_view()
    };
    let add = move |_| {
        if let Some(routine) = routine.get_untracked() {
            picking.extend(&routine);
        }
    };
    let is_tiny = Memo::new(move |_| routine.with(|it| it.as_ref().is_some_and(|it| it.is_tiny)));
    let switch_tiny = move |_| {
        open_routine.change(|routine| Routine {
            is_tiny: !routine.is_tiny,
            ..routine.clone()
        });
    };
    let place =
        Memo::new(move |_| routine.with(|it| it.as_ref().map(|it| it.place).unwrap_or_default()));
    let choose_place = move |place| {
        open_routine.change(|routine| Routine {
            place,
            ..routine.clone()
        });
    };
    let content = move || {
        if open_routine.is_editing.get() {
            view! { <EditedRoutine open_routine routine /> }.into_any()
        } else {
            view! {
                <SettingsSection title=t_string!(i18n, routine.exercises)>
                    <SettingsGroup>
                        {exercises}
                        <SettingsAction
                            label=t_string!(i18n, routine.add)
                            is_tinted=true
                            on_tap=add
                        />
                    </SettingsGroup>
                </SettingsSection>
                <SettingsSection title=t_string!(i18n, movement_place.title)>
                    <PlaceControl place on_choose=choose_place />
                </SettingsSection>
                <div class="mt-4 grid gap-2">
                    <SettingsGroup>
                        <SwitchRow
                            label=t_string!(i18n, workout_plan.tiny)
                            is_on=is_tiny
                            disabled=false
                            on_toggle=switch_tiny
                        />
                    </SettingsGroup>
                    <SettingsFooter text=t_string!(i18n, routine.tiny_intro) />
                </div>
            }
            .into_any()
        }
    };
    view! { <div class="grid shrink-0 grid-cols-1 gap-3">{content}</div> }
}

#[component]
fn EditedRoutine(open_routine: OpenRoutine, routine: Memo<Option<Routine>>) -> impl IntoView {
    let i18n = use_i18n();
    let delete = NodeRef::<html::Button>::new();
    let asks = RwSignal::new(false);
    view! {
        <div class="mt-4">
            <SettingsGroup>
                <NameField open_routine routine />
            </SettingsGroup>
        </div>
        <SettingsSection title=t_string!(i18n, routine.exercises)>
            <ExerciseOrder open_routine routine />
            <SettingsFooter text=t_string!(i18n, routine.drag) />
        </SettingsSection>
        <div class="mt-4">
            <SettingsGroup>
                <SettingsAction
                    label=t_string!(i18n, routine.delete)
                    is_destructive=true
                    on_tap=move |_| asks.set(true)
                    {..}
                    node_ref=delete
                />
            </SettingsGroup>
        </div>
        <DeleteQuestion
            open_routine
            asks
            source=delete
            question=t_string!(i18n, routine.delete_question)
        />
    }
}

/// Asked before a Routine goes, at the button `source` that would delete it.
#[component]
pub fn DeleteQuestion(
    open_routine: OpenRoutine,
    asks: RwSignal<bool>,
    source: NodeRef<html::Button>,
    question: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    let page = untrack(|| open_routine.pages.current());
    Effect::new(move |_| {
        if open_routine.pages.current() != page {
            asks.set(false);
        }
    });
    let keep = move |()| {
        asks.set(false);
        if let Some(source) = source.get_untracked() {
            focus(&source);
        }
    };
    let delete = move |_| {
        asks.set(false);
        open_routine.delete();
    };
    view! {
        <Confirmation
            open=asks
            source
            title=question
            go_on_label=t_string!(i18n, routine.keep)
            on_go_on=keep
        >
            <ConfirmationButton
                label=t_string!(i18n, routine.delete)
                is_destructive=true
                on_tap=delete
            />
        </Confirmation>
    }
}

/// Saved once the owner leaves it, as in the settings. What can't be saved yet stays in it.
#[component]
fn NameField(open_routine: OpenRoutine, routine: Memo<Option<Routine>>) -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::<html::Input>::new();
    let place = NodeRef::<html::Div>::new();
    let is_in_it = RwSignal::new(false);
    let is_refused = RwSignal::new(false);
    let saved = Memo::new(move |_| routine.with(|it| it.as_ref().map(|it| it.name.clone())));
    let shown = move || open_routine.typed().or_else(|| saved.get());
    // Never under the owner's fingers, which would disturb dictation.
    Effect::new(move |_| {
        let (name, is_in_it) = (shown().unwrap_or_default(), is_in_it.get());
        if let Some(field) = field.get().filter(|_| !is_in_it)
            && field.value() != name
        {
            field.set_value(&name);
        }
    });
    let save = move |name: String| {
        let Some(before) = untrack(|| open_routine.routine()) else {
            return;
        };
        match before.renamed(&name) {
            Some(after) if after != before => {
                open_routine.set_typed(Some(name));
                open_routine.changes.change_routine(before, after);
            }
            renamed => {
                open_routine.set_typed(None);
                is_refused.set(renamed.is_none());
            }
        }
    };
    let leave = move |event| {
        open_routine.changes.set_typed(false);
        save(event_target_value(&event));
        // Last, so that what is in the field then is what stays there.
        is_in_it.set(false);
    };
    let explanation = move || {
        if is_refused.get() {
            let words = t_string!(i18n, routine.needs_name);
            return Some(view! { <p class="pt-1 text-pretty">{words}</p> }.into_any());
        }
        let typed = open_routine.typed().filter(|_| !is_in_it.get())?;
        // What is saved right now shows as the owner's wish already.
        if saved.get().as_deref() == Some(typed.trim()) {
            return None;
        }
        Some(
            view! {
                <p class="pt-1 text-pretty">{t_string!(i18n, routine.name_not_saved)}</p>
                <div class="-mx-2.5 text-tint">
                    <QuietAction
                        label=t_string!(i18n, retry)
                        on_tap=move |_| save(typed.clone())
                    />
                </div>
            }
            .into_any(),
        )
    };
    let label = t_string!(i18n, routine.name);
    view! {
        <FieldRow label place explanation>
            <input
                node_ref=field
                class="min-h-11 min-w-0 grow basis-40 rounded-full bg-sheet px-3.5 outline-offset-0"
                type="text"
                aria-label=label
                autocomplete="off"
                enterkeyhint="done"
                maxlength=Routine::NAME_FITS.to_string()
                on:focus=move |_| is_in_it.set(true)
                on:input=move |event| {
                    is_refused.set(false);
                    open_routine.changes.set_typed(true);
                    open_routine.set_typed(Some(event_target_value(&event)));
                }
                on:blur=leave
                on:keydown=move |event| {
                    if event.key() == "Enter" && let Some(field) = field.get_untracked() {
                        _ = field.blur();
                    }
                }
            />
        </FieldRow>
    }
}

/// The page of an exercise in a Routine.
#[component]
pub fn RoutineExercisePage(open_routine: OpenRoutine) -> impl IntoView {
    let i18n = use_i18n();
    let amount = last_shown(move || open_routine.amount());
    // The steppers stay while their numbers change.
    let parts = Memo::new(move |_| {
        let parts = amount.get().map(Amount::parts).unwrap_or_default();
        parts.into_iter().map(|(part, _)| part).collect::<Vec<_>>()
    });
    let steppers = move || {
        let parts = parts.get().into_iter();
        parts
            .map(|part| view! { <Stepper open_routine amount part /> })
            .collect_view()
    };
    let remove = NodeRef::<html::Button>::new();
    let asks = RwSignal::new(false);
    let on_remove = move |_| {
        let exercise = untrack(|| open_routine.exercise());
        if let Some(exercise) = exercise {
            open_routine.remove(&exercise, asks);
        }
    };
    view! {
        <div class="grid shrink-0 grid-cols-1 gap-3">
            <SettingsGroup>{steppers}</SettingsGroup>
            <div class="mt-4">
                <SettingsGroup>
                    <SettingsAction
                        label=t_string!(i18n, routine.remove_this)
                        on_tap=on_remove
                        is_destructive=true
                        {..}
                        node_ref=remove
                    />
                </SettingsGroup>
            </div>
            <DeleteQuestion
                open_routine
                asks
                source=remove
                question=t_string!(i18n, routine.last_question)
            />
        </div>
    }
}

impl OpenRoutine {
    /// Takes an exercise out, or `asks` first if the Routine would go with it. Tells whether it
    /// did.
    pub fn remove(self, exercise: &Exercise, asks: RwSignal<bool>) -> bool {
        let without = untrack(|| self.routine()).and_then(|it| it.without(exercise));
        let has_removed = without.is_some();
        match without {
            Some(without) => self.change(|_| without),
            None => asks.set(true),
        }
        has_removed
    }
}

/// How long a finger rests on plus or minus before it counts on by itself, and then for each step.
const COUNTS_ON_AFTER: Duration = Duration::from_millis(500);
const COUNTS_ON_EVERY: Duration = Duration::from_millis(100);

/// One number, with minus and plus.
#[component]
fn Stepper(
    open_routine: OpenRoutine,
    amount: Memo<Option<Amount>>,
    part: AmountPart,
) -> impl IntoView {
    let i18n = use_i18n();
    let label = part_name(i18n, part);
    let value = move || {
        let parts = amount.get()?.parts();
        parts.into_iter().find(|it| it.0 == part).map(|it| it.1)
    };
    view! {
        <div class="list-row flex flex-wrap items-center gap-x-3 gap-y-1">
            <span class="min-w-0 grow font-medium wrap-anywhere hyphens-auto">{label}</span>
            <span class="ml-auto flex items-center gap-3">
                <output class="min-w-8 text-right tabular-nums" aria-label=label>
                    {value}
                </output>
                <span class="flex rounded-full bg-sheet">
                    <StepButton
                        open_routine
                        amount
                        part
                        step=Step::Less
                        label=t_string!(i18n, amount.less, part = label)
                    />
                    <span class="my-2.5 w-px bg-line" aria-hidden="true"></span>
                    <StepButton
                        open_routine
                        amount
                        part
                        step=Step::More
                        label=t_string!(i18n, amount.more, part = label)
                    />
                </span>
            </span>
        </div>
    }
}

/// One tap is one step, and a finger that stays counts on, as on an iPhone.
#[component]
fn StepButton(
    open_routine: OpenRoutine,
    amount: Memo<Option<Amount>>,
    part: AmountPart,
    step: Step,
    label: String,
) -> impl IntoView {
    let gestures = expect_context::<PageGestures>();
    let is_at_end = Memo::new(move |_| amount.get().is_none_or(|it| it.step(part, step).is_none()));
    // Another one for each finger that comes or goes, so that a count knows when its own is over.
    let press = StoredValue::new(0_u32);
    // The click that follows then is no further step.
    let has_counted = StoredValue::new(false);
    let stop = move || press.update_value(|press| *press += 1);
    let on_press = move |_| {
        stop();
        has_counted.set_value(false);
        let this = press.get_value();
        let count = Callback::new(move |()| {
            let goes_on = press.try_get_value() == Some(this);
            // The finger may be moving the page.
            if goes_on && !gestures.has_touch() {
                has_counted.set_value(true);
                open_routine.step(part, step);
            }
            goes_on
        });
        count_on(count, COUNTS_ON_AFTER);
    };
    let on_tap = move |event: MouseEvent| {
        // A key or VoiceOver makes a click without a finger, which always counts.
        if event.detail() == 0 || !has_counted.get_value() {
            open_routine.step(part, step);
        }
    };
    let lines = match step {
        Step::Less => "M6 12h12",
        Step::More => "M12 6v12M6 12h12",
    };
    view! {
        <button
            class="pressable grid min-h-11 min-w-12.5 place-items-center rounded-full aria-disabled:delay-0!"
            aria-label=label
            aria-disabled=move || is_at_end.get().to_string()
            on:pointerdown=on_press
            on:pointerup=move |_| stop()
            on:pointercancel=move |_| stop()
            on:pointerleave=move |_| stop()
            on:click=on_tap
        >
            <svg
                class="size-5 fill-none stroke-current"
                viewBox="0 0 24 24"
                stroke-width="2.4"
                stroke-linecap="round"
                aria-hidden="true"
            >
                <path d=lines />
            </svg>
        </button>
    }
}

/// Calls `count` after a while, and then again and again for as long as it says so.
fn count_on(count: Callback<(), bool>, after: Duration) {
    let next = move || {
        if count.try_run(()) == Some(true) {
            count_on(count, COUNTS_ON_EVERY);
        }
    };
    set_timeout(next, after);
}
