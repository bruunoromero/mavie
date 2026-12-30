//! What a Workout with a Routine shows: one exercise at a time, and one tap for each set.

use crate::{
    app::Backend,
    clock::now,
    components::{Dock, Icon, IconButton, MainAction, QuietAction},
    exercises::{exercise_name, kilograms, set_words, unit},
    fuel_editor::focus,
    i18n::*,
    page_frame::PAGE_TITLE_ID,
};
use leptos::{html, prelude::*, wasm_bindgen::JsCast};
use mavie_rules::{
    Action, RunningWorkout, Screen, Step, TrackedSet, Weight, WorkoutExercise, WorkoutId,
};

/// The numbers of the set that the owner is at, once they changed any. It outlives the page, so
/// that a look at the home loses nothing.
#[derive(Clone, Copy)]
pub struct ChangedSet {
    set: RwSignal<Option<(SetPlace, TrackedSet)>>,
    /// Where they asked for a weight with body weight: in which Workout, for which exercise.
    adds_weight: RwSignal<Option<(WorkoutId, usize)>>,
}

/// Which Workout, which of its exercises and which set of that.
type SetPlace = (WorkoutId, usize, usize);

impl ChangedSet {
    pub fn new() -> Self {
        Self {
            set: RwSignal::new(None),
            adds_weight: RwSignal::new(None),
        }
    }

    /// Whether a reload would lose a number, because its set isn't done yet.
    pub fn is_waiting(self, screen: Option<&Screen>) -> bool {
        let changed = self.set.get().map(|(place, _)| place);
        let workout = screen.and_then(|screen| screen.workout(&now()));
        let next = workout.and_then(|it| Shown::new(it, self)?.next);
        changed.is_some() && next.map(|(place, _)| place) == changed
    }

    /// What was changed for `place`, and for no other.
    fn of(self, place: SetPlace) -> Option<TrackedSet> {
        let (changed, set) = self.set.get()?;
        (changed == place).then_some(set)
    }

    /// The numbers of the next set in `shown`, once `change` has changed them.
    fn change(
        self,
        shown: Memo<Option<Shown>>,
        change: impl FnOnce(&WorkoutExercise, TrackedSet) -> Option<TrackedSet>,
    ) {
        let next = shown.with_untracked(|it| {
            let shown = it.as_ref()?;
            let (place, set) = shown.next?;
            Some((place, change(&shown.exercise, set)?))
        });
        if next.is_some() {
            self.set.set(next);
        }
    }
}

/// The exercise that the Workout is at, or the last one once all is done.
#[derive(Clone, PartialEq)]
struct Shown {
    exercise: WorkoutExercise,
    at: usize,
    count: usize,
    /// The set to do next, with its numbers.
    next: Option<(SetPlace, TrackedSet)>,
}

impl Shown {
    fn new(workout: &RunningWorkout, changed: ChangedSet) -> Option<Self> {
        let count = workout.exercises.len();
        let at = workout.current_at().unwrap_or(count.checked_sub(1)?);
        let exercise = workout.exercises.get(at)?.clone();
        let next = exercise.next_at().zip(exercise.next_set());
        let next = next.map(|(set_at, filled_in)| {
            let place = (workout.id, at, set_at);
            (place, changed.of(place).unwrap_or(filled_in))
        });
        Some(Self {
            exercise,
            at,
            count,
            next,
        })
    }
}

#[component]
pub fn WorkoutSets(
    /// It stays while the page leaves.
    workout: Memo<Option<RunningWorkout>>,
    changed: ChangedSet,
    backend: Backend,
    on_finish: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let shown = Memo::new(move |_| Shown::new(workout.get().as_ref()?, changed));
    let name = move || shown.with(|it| Some(exercise_name(i18n, &it.as_ref()?.exercise.exercise)));
    let position = move || {
        let (at, count) = shown.with(|it| it.as_ref().map(|it| (it.at + 1, it.count)))?;
        Some(t_string!(i18n, workout.position, at, count))
    };
    let last_time = move || {
        shown.with(|it| {
            let WorkoutExercise { last_time, .. } = it.as_ref()?.exercise;
            Some(match last_time {
                Some(set) => {
                    let set = set_words(i18n, it.as_ref()?.exercise.part(), set);
                    t_string!(i18n, workout.last_time, set).to_owned()
                }
                None => t_string!(i18n, workout.first_time).to_owned(),
            })
        })
    };
    // The button for a set keeps the focus, so VoiceOver would say nothing about what comes next.
    let in_words = move || {
        let shown = shown.get()?;
        let sets = shown.exercise.sets.len();
        let (_, _, at) = shown.next?.0;
        let exercise = exercise_name(i18n, &shown.exercise.exercise).to_string();
        Some(t_string!(i18n, workout.doing, exercise, set = at + 1, sets))
    };
    let sets = Memo::new(move |_| {
        let sets = shown.with(|it| it.as_ref().map(|it| it.exercise.sets.clone()));
        let is_done = |set: &Option<TrackedSet>| set.is_some();
        sets.unwrap_or_default()
            .iter()
            .map(is_done)
            .collect::<Vec<_>>()
    });
    let circles = move || {
        let sets = sets.get();
        (sets.len() > 1).then(|| {
            sets.into_iter()
                .map(|is_done| view! { <Circle is_done /> })
                .collect_view()
        })
    };
    let has_next =
        Memo::new(move |_| shown.with(|it| it.as_ref().is_some_and(|it| it.next.is_some())));

    let label = Signal::derive(move || {
        let words = shown.with(|it| {
            let shown = it.as_ref()?;
            let (_, _, at) = shown.next?.0;
            Some(if shown.exercise.sets.len() > 1 {
                t_string!(i18n, workout.set_done, set = at + 1)
            } else {
                t_string!(i18n, workout.exercise_done).to_owned()
            })
        });
        words.unwrap_or_else(|| t_string!(i18n, workout.finish_last).to_owned())
    });
    let go_on = move |_| {
        let next = shown.with_untracked(|it| it.as_ref()?.next);
        match (next, workout.get_untracked()) {
            (Some((_, set)), Some(workout)) => {
                backend.act(Action::SaveWorkout(workout.with_set(set)));
            }
            _ => on_finish.run(()),
        }
    };
    view! {
        <div class="my-auto grid shrink-0 grid-cols-1 gap-4 py-2 text-center">
            <div>
                <p class="text-lead opacity-85">{position}</p>
                <h1 id=PAGE_TITLE_ID class="mt-1 text-exercise text-balance wrap-anywhere hyphens-auto">
                    {name}
                </h1>
                <p class="mt-1.25 text-lead text-pretty opacity-85">{last_time}</p>
            </div>
            <div class="flex flex-wrap justify-center gap-2 empty:hidden" aria-hidden="true">
                {circles}
            </div>
            <p role="status" class="sr-only">
                {in_words}
            </p>
            <Show
                when=move || has_next.get()
                fallback=move || {
                    view! {
                        <p class="text-title">{t_string!(i18n, workout.all_done)}</p>
                    }
                }
            >
                <div class="grid grid-cols-1 gap-3">
                    <WeightOf shown changed />
                    <Count shown changed />
                </div>
            </Show>
        </div>
        <Dock>
            <MainAction label disabled=busy on_tap=go_on />
        </Dock>
    }
}

/// One of the sets, with a tick once it is done.
#[component]
fn Circle(is_done: bool) -> impl IntoView {
    view! {
        <span
            data-is-done=is_done.to_string()
            class="grid size-6.5 shrink-0 place-items-center rounded-full border-2 border-ink data-[is-done=true]:bg-ink data-[is-done=true]:text-sheet"
        >
            {is_done
                .then(|| {
                    view! {
                        <svg
                            class="size-4 fill-none stroke-current"
                            viewBox="0 0 24 24"
                            stroke-width="3"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <path d="M5 13l5 5L19 7" />
                        </svg>
                    }
                })}
        </span>
    }
}

/// How many repetitions, seconds or minutes, for this set alone.
#[component]
fn Count(shown: Memo<Option<Shown>>, changed: ChangedSet) -> impl IntoView {
    let i18n = use_i18n();
    let count = Memo::new(move |_| shown.with(|it| Some(it.as_ref()?.next?.1.count)));
    let words = move |count| {
        shown
            .with(|it| Some(unit(i18n, it.as_ref()?.exercise.part(), count)))
            .unwrap_or_default()
    };
    view! {
        <Number
            shown
            changed
            step=WorkoutExercise::step
            part=Signal::derive(move || words(0))
        >
            <output class="block min-w-0">
                <span class="block text-number tabular-nums">{count}</span>
                " "
                <span class="block text-body opacity-80">{move || count.get().map(words)}</span>
            </output>
        </Number>
    }
}

/// How much weight, for this set and those that follow. With body weight it is only offered.
#[component]
fn WeightOf(shown: Memo<Option<Shown>>, changed: ChangedSet) -> impl IntoView {
    let i18n = use_i18n();
    let exercise = Memo::new(move |_| {
        shown.with(|it| {
            let (workout, at, _) = it.as_ref()?.next?.0;
            Some((workout, at))
        })
    });
    let is_shown = Memo::new(move |_| {
        let shows_one = shown.with(|it| it.as_ref().is_some_and(|it| it.exercise.shows_weight()));
        let adds_one = changed.adds_weight.get();
        shows_one || adds_one.is_some() && adds_one == exercise.get()
    });
    let is_offered = Memo::new(move |_| {
        !is_shown.get()
            && shown.with(|it| it.as_ref().is_some_and(|it| it.exercise.can_have_weight()))
    });
    let card = NodeRef::<html::Div>::new();
    let add = move |_| {
        changed.adds_weight.set(exercise.get_untracked());
        // The button that had the focus is gone. The field would bring no keyboard by now.
        request_animation_frame(move || {
            let more = card.get_untracked();
            let more = more.and_then(|it| it.query_selector("span > button").ok()?);
            if let Some(more) = more {
                focus(more.unchecked_ref());
            }
        });
    };
    view! {
        <Show when=move || is_offered.get()>
            <div class="text-tint">
                <QuietAction label=t_string!(i18n, workout.add_weight) on_tap=add />
            </div>
        </Show>
        <Show when=move || is_shown.get()>
            <div node_ref=card>
                <Number
                    shown
                    changed
                    step=WorkoutExercise::step_weight
                    part=Signal::derive(move || t_string!(i18n, workout.weight))
                >
                    <WeightField shown changed />
                </Number>
            </div>
        </Show>
    }
}

/// Any weight, or none while it is empty. What stands in it is always what counts.
#[component]
fn WeightField(shown: Memo<Option<Shown>>, changed: ChangedSet) -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::<html::Input>::new();
    let weight = Memo::new(move |_| shown.with(|it| it.as_ref()?.next?.1.weight));
    let is_long = Memo::new(move |_| weight.get().is_some_and(|it| kilograms(it).len() > 5));
    let show = move || {
        // Chromium also tells a field that it is left while the rest is gone already.
        if let Some(weight) = weight.try_get_untracked()
            && let Some(field) = field.get_untracked()
        {
            field.set_value(&weight.map(kilograms).unwrap_or_default());
        }
    };
    // Not what it says already: "7," stays while the owner types on.
    Effect::new(move |_| {
        let weight = weight.get();
        if field
            .get()
            .is_some_and(|it| Weight::typed(&it.value()) != Ok(weight))
        {
            show();
        }
    });
    let on_input = move |event| match Weight::typed(&event_target_value(&event)) {
        Ok(weight) => changed.change(shown, |_, set| Some(TrackedSet { weight, ..set })),
        Err(_) => show(),
    };
    view! {
        <label class="block min-w-0">
            <input
                node_ref=field
                type="text"
                inputmode="decimal"
                class="block w-full min-w-0 scroll-mt-4 bg-transparent text-center text-number tabular-nums placeholder:text-ink/75 data-[is-long=true]:text-exercise"
                // More than "112,5" has no room between the buttons.
                data-is-long=move || is_long.get().to_string()
                aria-label=t_string!(i18n, workout.weight_label)
                placeholder="–"
                autocomplete="off"
                on:input=on_input
                on:blur=move |_| show()
            />
            <span class="block text-body opacity-80">{t_string!(i18n, workout.kilograms)}</span>
        </label>
    }
}

/// A large number between a minus and a plus.
#[component]
fn Number(
    shown: Memo<Option<Shown>>,
    changed: ChangedSet,
    step: fn(&WorkoutExercise, TrackedSet, Step) -> Option<TrackedSet>,
    /// What the buttons are heard to change.
    part: Signal<&'static str>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let button = move |icon, by, label: Signal<String>| {
        let is_at_end = Memo::new(move |_| {
            shown.with(|it| {
                let next = it.as_ref().and_then(|it| Some((&it.exercise, it.next?.1)));
                next.is_none_or(|(exercise, set)| step(exercise, set, by).is_none())
            })
        });
        view! {
            // It can be tapped again after the next one, so it keeps the focus at its end.
            <IconButton
                attr:aria-disabled=move || is_at_end.get().to_string()
                class="min-h-14 min-w-14 bg-sheet aria-disabled:delay-0!"
                icon
                label
                on_tap=move |_| changed.change(shown, |exercise, set| step(exercise, set, by))
            />
        }
    };
    let less = Signal::derive(move || t_string!(i18n, workout.less, part = part.get()));
    let more = Signal::derive(move || t_string!(i18n, workout.more, part = part.get()));
    view! {
        <div class="@container rounded-half-sheet bg-card px-4 py-2">
            // With large text the number stands above the buttons.
            <div class="grid min-h-27 grid-cols-[auto_1fr_auto] items-center gap-2">
                {button(Icon::Minus, Step::Less, less)}
                <div class="min-w-0 @max-[17rem]:order-first @max-[17rem]:col-span-3">
                    {children()}
                </div>
                <span class="col-start-3">{button(Icon::Plus, Step::More, more)}</span>
            </div>
        </div>
    }
}
