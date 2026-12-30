//! What a Workout with a Routine shows: one exercise at a time, and one tap for each set.

use crate::{
    app::Backend,
    clock::now,
    components::{ActionPair, Dock, Icon, IconButton, MainAction, QuietAction},
    exercises::{exercise_name, kilograms, set_words, unit},
    fuel_editor::focus,
    i18n::*,
    page_frame::PAGE_TITLE_ID,
    storage::{read, write},
};
use leptos::{html, prelude::*, wasm_bindgen::JsCast};
use mavie_rules::{RunningWorkout, Screen, Step, TrackedSet, Weight, WorkoutExercise, WorkoutId};
use serde::{Deserialize, Serialize};

/// The numbers that the owner changed in a Workout for sets that aren't done. They are kept on the
/// phone, so that neither a look at the home nor a closed app loses them.
#[derive(Clone, Copy)]
pub struct Tracking {
    /// How many, for any set, because the owner may come back to one later.
    counts: RwSignal<Vec<(SetPlace, u16)>>,
    /// The weights, apart from those: whichever the owner left alone goes on following what is
    /// filled in.
    weights: RwSignal<Vec<(SetPlace, Option<Weight>)>>,
    /// Where they asked for a weight with body weight: in which Workout, for which exercise.
    adds_weight: RwSignal<Vec<(WorkoutId, usize)>>,
    /// The set that is done and to be corrected.
    correcting: RwSignal<Option<SetPlace>>,
}

const KEPT_KEY: &str = "workout_numbers";

/// One set, by which exercise of the Workout and which of its sets that is.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct SetPlace {
    workout: WorkoutId,
    exercise: usize,
    set: usize,
}

/// Two taps on the button for a set are one if they are this close.
const SAME_TAP_MS: f64 = 400.;

impl Tracking {
    /// Call it once: it keeps them for as long as the app lives.
    pub fn new() -> Self {
        let kept = read(KEPT_KEY).and_then(|kept| serde_json::from_str(&kept).ok());
        let (counts, weights, adds_weight) = kept.unwrap_or_default();
        let tracking = Self {
            counts: RwSignal::new(counts),
            weights: RwSignal::new(weights),
            adds_weight: RwSignal::new(adds_weight),
            correcting: RwSignal::new(None),
        };
        Effect::new(move |_| {
            let kept = (
                tracking.counts.get(),
                tracking.weights.get(),
                tracking.adds_weight.get(),
            );
            if let Ok(kept) = serde_json::to_string(&kept) {
                write(KEPT_KEY, &kept);
            }
        });
        tracking
    }

    /// Whether a reload would lose a number, because its set isn't saved with it.
    pub fn is_waiting(self, screen: Option<&Screen>) -> bool {
        let time = now();
        let workout = screen.and_then(|screen| screen.workout(&time));
        let is_lacking = |place: SetPlace, has: &dyn Fn(TrackedSet) -> bool| {
            let workout = workout.filter(|it| it.id == place.workout);
            workout.is_some_and(|workout| {
                let exercise = workout.exercises.get(place.exercise);
                let done = exercise.and_then(|it| *it.sets.get(place.set)?);
                !done.is_some_and(has)
            })
        };
        let counts = self.counts.get();
        let weights = self.weights.get();
        let mut counts = counts.into_iter();
        let mut weights = weights.into_iter();
        counts.any(|(place, count)| is_lacking(place, &|it| it.count == count))
            || weights.any(|(place, weight)| is_lacking(place, &|it| it.weight == weight))
    }

    /// `filled_in` with what was changed for `place`.
    fn of(self, place: SetPlace, filled_in: TrackedSet) -> TrackedSet {
        TrackedSet {
            count: find(self.counts, place).unwrap_or(filled_in.count),
            weight: find(self.weights, place).unwrap_or(filled_in.weight),
        }
    }

    fn forget(self, place: SetPlace) {
        keep(self.counts, place, None);
        keep(self.weights, place, None);
    }

    /// The numbers that `shown` has, once `change` has changed them.
    fn change(
        self,
        shown: Memo<Option<Shown>>,
        change: impl FnOnce(&WorkoutExercise, TrackedSet) -> Option<TrackedSet>,
    ) {
        let changed = shown.with_untracked(|it| {
            let shown = it.as_ref()?;
            let (place, set) = shown.set?;
            Some((place, set, change(&shown.exercise, set)?))
        });
        let Some((place, before, set)) = changed else {
            return;
        };
        if set.count != before.count {
            keep(self.counts, place, Some(set.count));
        }
        if set.weight != before.weight {
            keep(self.weights, place, Some(set.weight));
        }
    }

    /// To a set of `workout` to correct it, or to none. What was typed to correct another one goes
    /// with leaving it.
    fn correct(self, place: Option<SetPlace>) {
        // Nor does a correction begin with what was typed before another device changed the set.
        for left in [self.correcting.get_untracked(), place]
            .into_iter()
            .flatten()
        {
            self.forget(left);
        }
        self.correcting.set(place);
    }
}

/// What was changed for `place`.
fn find<T: Copy + Send + Sync + 'static>(
    all: RwSignal<Vec<(SetPlace, T)>>,
    place: SetPlace,
) -> Option<T> {
    all.with(|all| Some(all.iter().find(|(it, _)| *it == place)?.1))
}

fn keep<T: Send + Sync + 'static>(
    all: RwSignal<Vec<(SetPlace, T)>>,
    place: SetPlace,
    changed: Option<T>,
) {
    all.update(|all| {
        // Those of a Workout from before are of no use any more.
        all.retain(|(it, _)| *it != place && it.workout == place.workout);
        all.extend(changed.map(|changed| (place, changed)));
    });
}

/// Goes to an exercise of `workout`, and maybe to one of its sets to correct that.
pub fn go(
    backend: Backend,
    tracking: Tracking,
    workout: &RunningWorkout,
    at: usize,
    correcting: Option<usize>,
) {
    tracking.correct(correcting.map(|set| SetPlace {
        workout: workout.id,
        exercise: at,
        set,
    }));
    backend.show_workout(&workout.go_to(at));
}

/// The exercise that the owner is at.
#[derive(Clone, PartialEq)]
struct Shown {
    workout: RunningWorkout,
    exercise: WorkoutExercise,
    at: usize,
    /// The set to do next, or the one to correct, with its numbers. `None` once all are done.
    set: Option<(SetPlace, TrackedSet)>,
    is_correcting: bool,
}

impl Shown {
    fn new(workout: RunningWorkout, tracking: Tracking) -> Option<Self> {
        let at = workout.current_at();
        let exercise = workout.current()?.clone();
        // Another device may have led elsewhere, or taken the set back.
        let correcting = tracking.correcting.get().and_then(|place| {
            let is_done = exercise.sets.get(place.set).is_some_and(Option::is_some);
            let is_here = place.workout == workout.id && place.exercise == at;
            (is_here && is_done).then_some(place.set)
        });
        let set = correcting.or_else(|| exercise.next_at()).and_then(|set| {
            let place = SetPlace {
                workout: workout.id,
                exercise: at,
                set,
            };
            Some((place, tracking.of(place, exercise.filled_in(set)?)))
        });
        Some(Self {
            workout,
            exercise,
            at,
            set,
            is_correcting: correcting.is_some(),
        })
    }
}

#[component]
pub fn WorkoutSets(
    /// It stays while the page leaves.
    workout: Memo<Option<RunningWorkout>>,
    tracking: Tracking,
    backend: Backend,
    on_finish: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let shown = Memo::new(move |_| Shown::new(workout.get()?, tracking));
    let name = move || shown.with(|it| Some(exercise_name(i18n, &it.as_ref()?.exercise.exercise)));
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
        let exercise = exercise_name(i18n, &shown.exercise.exercise).to_string();
        Some(match shown.set {
            Some((place, _)) => {
                t_string!(i18n, workout.doing, exercise, set = place.set + 1, sets)
            }
            None => format!("{exercise}. {}", t_string!(i18n, workout.all_done)),
        })
    };
    let has_set =
        Memo::new(move |_| shown.with(|it| it.as_ref().is_some_and(|it| it.set.is_some())));
    let is_correcting =
        Memo::new(move |_| shown.with(|it| it.as_ref().is_some_and(|it| it.is_correcting)));

    // For when what had the focus is gone after a tap on it.
    let main_action = NodeRef::<html::Button>::new();
    let lost_focus = RwSignal::new(false);
    Effect::new(move |_| {
        if lost_focus.get() {
            lost_focus.set(false);
            request_animation_frame(move || {
                if let Some(button) = main_action.get_untracked() {
                    focus(&button);
                }
            });
        }
    });
    let go = move |at, correcting| {
        if let Some(workout) = workout.get_untracked() {
            go(backend, tracking, &workout, at, correcting);
        }
    };
    let leave_set = move |_| {
        if let Some(shown) = shown.get_untracked() {
            go(shown.at, None);
            lost_focus.set(true);
        }
    };
    let take_back = move |_| {
        if let Some(shown) = shown.get_untracked()
            && let Some((place, _)) = shown.set
        {
            // It may have been marked too early, so what the owner typed for it waits for it.
            let done = shown.exercise.filled_in(place.set);
            tracking.correct(None);
            keep(tracking.counts, place, done.map(|it| it.count));
            keep(tracking.weights, place, done.map(|it| it.weight));
            backend.track(shown.workout.with_set_at(place.set, None, &now()));
            lost_focus.set(true);
        }
    };

    // Only the end needs the backend.
    let is_finishing = Signal::derive(move || {
        let is_last = shown.with(|it| {
            it.as_ref()
                .is_some_and(|it| it.set.is_none() && it.workout.next_open().is_none())
        });
        is_last && busy.get()
    });
    let label = Signal::derive(move || {
        let words = shown.with(|it| {
            let shown = it.as_ref()?;
            Some(match shown.set {
                Some((place, _)) if shown.is_correcting => {
                    t_string!(i18n, workout.save_set, set = place.set + 1)
                }
                Some((place, _)) if shown.exercise.sets.len() > 1 => {
                    t_string!(i18n, workout.set_done, set = place.set + 1)
                }
                Some(_) => t_string!(i18n, workout.exercise_done).to_owned(),
                None => {
                    shown.workout.next_open()?;
                    t_string!(i18n, workout.go_to_open).to_owned()
                }
            })
        });
        words.unwrap_or_else(|| t_string!(i18n, workout.finish_last).to_owned())
    });
    let last_tap = StoredValue::new(0.);
    let go_on = move |_| {
        // The second of two quick taps would mark the next set too, or even finish.
        let tapped = js_sys::Date::now();
        let last = last_tap.try_update_value(|last| std::mem::replace(last, tapped));
        if last.is_some_and(|last| (tapped - last).abs() < SAME_TAP_MS) {
            return;
        }
        let Some(shown) = shown.get_untracked() else {
            return;
        };
        let workout = &shown.workout;
        match shown.set {
            // Nothing to save.
            Some((place, numbers))
                if shown.is_correcting && shown.exercise.filled_in(place.set) == Some(numbers) =>
            {
                go(shown.at, None);
            }
            Some((place, numbers)) => {
                backend.track(if shown.is_correcting {
                    workout.with_set_at(place.set, Some(numbers), &now())
                } else {
                    workout.with_set(numbers, &now())
                });
                tracking.correct(None);
                tracking.forget(place);
            }
            None => match workout.next_open() {
                Some(open) => go(open, None),
                None => on_finish.run(()),
            },
        }
    };
    view! {
        <div class="my-auto grid shrink-0 grid-cols-1 gap-3 py-2 text-center">
            <div>
                <h1 id=PAGE_TITLE_ID class="text-exercise text-balance wrap-anywhere hyphens-auto">
                    {name}
                </h1>
                <p class="mt-1.25 text-lead text-pretty opacity-85">{last_time}</p>
            </div>
            <Circles shown go />
            <p role="status" class="sr-only">
                {in_words}
            </p>
            <Show
                when=move || has_set.get()
                fallback=move || {
                    view! {
                        <p class="text-title">{t_string!(i18n, workout.all_done)}</p>
                    }
                }
            >
                <div class="grid grid-cols-1 gap-3">
                    <WeightOf shown tracking />
                    <Count shown tracking />
                </div>
            </Show>
            <Show
                when=move || is_correcting.get()
                fallback=move || {
                    view! {
                        <div class="grid grid-cols-2 items-center gap-3">
                            <Neighbour is_back=true shown go lost_focus />
                            <Neighbour is_back=false shown go lost_focus />
                        </div>
                    }
                }
            >
                <ActionPair>
                    <QuietAction
                        label=t_string!(i18n, workout.take_back)
                        on_tap=take_back
                    />
                    <QuietAction
                        label=t_string!(i18n, workout.leave_set)
                        on_tap=leave_set
                    />
                </ActionPair>
            </Show>
        </div>
        <Dock>
            <MainAction label disabled=is_finishing on_tap={go_on} {..} node_ref=main_action />
        </Dock>
    }
}

/// The sets of the exercise. A tap on one that is done corrects it, and one more leaves it so.
#[component]
fn Circles(
    shown: Memo<Option<Shown>>,
    go: impl Fn(usize, Option<usize>) + Copy + Send + 'static,
) -> impl IntoView {
    const CIRCLE: &str = "grid size-6.5 place-items-center rounded-full border-2 border-ink";
    let i18n = use_i18n();
    let exercise = Memo::new(move |_| {
        shown.with(|it| {
            let shown = it.as_ref()?;
            Some((shown.at, shown.exercise.clone()))
        })
    });
    let correcting = Memo::new(move |_| {
        shown.with(|it| {
            let shown = it.as_ref().filter(|it| it.is_correcting)?;
            shown.set.map(|(place, _)| place.set)
        })
    });
    let circle = move |at: usize, set: usize, done: Option<String>| {
        let Some(done) = done else {
            return view! {
                <span class="grid size-11 place-items-center" aria-hidden="true">
                    <span class=CIRCLE></span>
                </span>
            }
            .into_any();
        };
        let is_corrected = Memo::new(move |_| correcting.get() == Some(set));
        view! {
            <button
                class="group pressable grid size-11 place-items-center rounded-full"
                aria-label=t_string!(i18n, workout.correct_set, set = set + 1, done)
                aria-pressed=move || is_corrected.get().to_string()
                on:click=move |_| go(at, (!is_corrected.get_untracked()).then_some(set))
            >
                <span class=format!(
                    "{CIRCLE} bg-ink text-sheet group-aria-pressed:outline-2 group-aria-pressed:outline-offset-2 group-aria-pressed:outline-ink",
                )>
                    <svg
                        class="size-4 fill-none stroke-current"
                        viewBox="0 0 24 24"
                        stroke-width="3"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                    >
                        <path d="M5 13l5 5L19 7" />
                    </svg>
                </span>
            </button>
        }
        .into_any()
    };
    let circles = move || {
        let (at, exercise) = exercise.get()?;
        // A single one says nothing until it is there to correct.
        if exercise.sets.len() == 1 && exercise.count_done() == 0 {
            return None;
        }
        let part = exercise.part();
        let sets = exercise.sets.into_iter().enumerate();
        let circles =
            sets.map(|(set, done)| circle(at, set, done.map(|it| set_words(i18n, part, it))));
        Some(circles.collect_view())
    };
    view! { <div class="flex flex-wrap justify-center empty:hidden">{circles}</div> }
}

/// The exercise before or after this one, a tap away.
#[component]
fn Neighbour(
    is_back: bool,
    shown: Memo<Option<Shown>>,
    go: impl Fn(usize, Option<usize>) + Copy + Send + Sync + 'static,
    lost_focus: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let there = Memo::new(move |_| {
        shown.with(|it| {
            let shown = it.as_ref()?;
            let at = shown.at.checked_add_signed(if is_back { -1 } else { 1 })?;
            let exercise = &shown.workout.exercises.get(at)?.exercise;
            Some((at, exercise_name(i18n, exercise).to_string()))
        })
    });
    let is_there = Memo::new(move |_| there.with(Option::is_some));
    let name = move || there.get().map(|(_, name)| name).unwrap_or_default();
    let label = move || {
        let name = name();
        if is_back {
            t_string!(i18n, workout.exercise_before, name)
        } else {
            t_string!(i18n, workout.exercise_after, name)
        }
    };
    let on_tap = move |_| {
        if let Some((at, _)) = there.get_untracked() {
            go(at, None);
            // Nothing comes further on, so the button is gone.
            if !is_there.get_untracked() {
                lost_focus.set(true);
            }
        }
    };
    let (class, arrow) = if is_back {
        ("text-left", "M15 6l-6 6 6 6")
    } else {
        ("col-start-2 flex-row-reverse text-right", "M9 6l6 6-6 6")
    };
    view! {
        <Show when=move || is_there.get()>
            <button
                class=format!(
                    "pressable flex min-h-11 min-w-0 items-center gap-1.5 rounded-half py-1 text-small font-medium {class}",
                )
                aria-label=label
                on:click=on_tap
            >
                <svg
                    class="size-4 shrink-0 fill-none stroke-current opacity-80"
                    viewBox="0 0 24 24"
                    stroke-width="2.5"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <path d=arrow />
                </svg>
                <span class="line-clamp-2 min-w-0 wrap-anywhere hyphens-auto">{name}</span>
            </button>
        </Show>
    }
}

/// How many repetitions, seconds or minutes, for this set alone.
#[component]
fn Count(shown: Memo<Option<Shown>>, tracking: Tracking) -> impl IntoView {
    let i18n = use_i18n();
    let count = Memo::new(move |_| shown.with(|it| Some(it.as_ref()?.set?.1.count)));
    let words = move |count| {
        shown
            .with(|it| Some(unit(i18n, it.as_ref()?.exercise.part(), count)))
            .unwrap_or_default()
    };
    view! {
        <Number
            shown
            tracking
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
fn WeightOf(shown: Memo<Option<Shown>>, tracking: Tracking) -> impl IntoView {
    let i18n = use_i18n();
    let is_shown = Memo::new(move |_| {
        let is_shown = shown.with(|it| {
            let shown = it.as_ref()?;
            let place = shown.set?.0;
            let adds_one = tracking
                .adds_weight
                .with(|all| all.contains(&(place.workout, place.exercise)));
            Some(shown.exercise.shows_weight(place.set) || adds_one)
        });
        is_shown.unwrap_or(false)
    });
    let is_offered = Memo::new(move |_| {
        !is_shown.get()
            && shown.with(|it| it.as_ref().is_some_and(|it| it.exercise.can_have_weight()))
    });
    let card = NodeRef::<html::Div>::new();
    let add = move |_| {
        if let Some(place) = shown.with_untracked(|it| Some(it.as_ref()?.set?.0)) {
            let adds_one = (place.workout, place.exercise);
            tracking.adds_weight.update(|all| all.push(adds_one));
        }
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
                    tracking
                    step=WorkoutExercise::step_weight
                    part=Signal::derive(move || t_string!(i18n, workout.weight))
                >
                    <WeightField shown tracking />
                </Number>
            </div>
        </Show>
    }
}

/// Any weight, or none while it is empty. What stands in it is always what counts.
#[component]
fn WeightField(shown: Memo<Option<Shown>>, tracking: Tracking) -> impl IntoView {
    let i18n = use_i18n();
    let field = NodeRef::<html::Input>::new();
    let weight = Memo::new(move |_| shown.with(|it| it.as_ref()?.set?.1.weight));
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
        Ok(weight) => tracking.change(shown, |_, set| Some(TrackedSet { weight, ..set })),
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
    tracking: Tracking,
    step: fn(&WorkoutExercise, TrackedSet, Step) -> Option<TrackedSet>,
    /// What the buttons are heard to change.
    part: Signal<&'static str>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let button = move |icon, by, label: Signal<String>| {
        let is_at_end = Memo::new(move |_| {
            shown.with(|it| {
                let next = it.as_ref().and_then(|it| Some((&it.exercise, it.set?.1)));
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
                on_tap=move |_| tracking.change(shown, |exercise, set| step(exercise, set, by))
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
