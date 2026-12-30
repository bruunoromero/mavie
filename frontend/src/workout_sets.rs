//! What a Workout with a Routine shows: one exercise at a time, and one tap for each set.

use crate::{
    app::Backend,
    clock::now,
    components::{ActionPair, Dock, Icon, IconButton, MainAction, QuietAction},
    exercises::{exercise_name, kilograms, set_words, unit},
    fuel_editor::focus,
    i18n::*,
    page_frame::PAGE_TITLE_ID,
};
use leptos::{html, prelude::*, wasm_bindgen::JsCast};
use mavie_rules::{
    Action, RunningWorkout, Screen, Step, TrackedSet, Weight, WorkoutExercise, WorkoutId,
};

/// What the owner did in a Workout that isn't saved: the numbers they changed, and where they went.
/// It outlives the page, so that a look at the home loses nothing.
#[derive(Clone, Copy)]
pub struct Tracking {
    /// Those of any set, because the owner may come back to one later.
    changed: RwSignal<Vec<(SetPlace, TrackedSet)>>,
    /// Where they asked for a weight with body weight: in which Workout, for which exercise.
    adds_weight: RwSignal<Vec<(WorkoutId, usize)>>,
    went: RwSignal<Option<Went>>,
}

/// Which Workout, which of its exercises and which set of that.
type SetPlace = (WorkoutId, usize, usize);

/// It only holds for the Workout as it was `from` there. Once anything new is saved, that says
/// where the owner is.
#[derive(Clone, PartialEq)]
struct Went {
    from: RunningWorkout,
    /// To which exercise.
    at: usize,
    /// Which of its sets that are done is to be corrected.
    correcting: Option<usize>,
}

impl Tracking {
    pub fn new() -> Self {
        Self {
            changed: RwSignal::new(Vec::new()),
            adds_weight: RwSignal::new(Vec::new()),
            went: RwSignal::new(None),
        }
    }

    /// Whether a reload would lose a number, because its set isn't saved with it.
    pub fn is_waiting(self, screen: Option<&Screen>) -> bool {
        let time = now();
        let workout = screen.and_then(|screen| screen.workout(&time));
        let is_lacking = |(place, changed): &(SetPlace, TrackedSet)| {
            let (id, at, set) = *place;
            workout.filter(|it| it.id == id).is_some_and(|workout| {
                let exercise = workout.exercises.get(at);
                exercise.and_then(|it| *it.sets.get(set)?) != Some(*changed)
            })
        };
        self.changed.with(|all| all.iter().any(is_lacking))
    }

    /// What was changed for `place`.
    fn of(self, place: SetPlace) -> Option<TrackedSet> {
        self.changed
            .with(|all| Some(all.iter().find(|(it, _)| *it == place)?.1))
    }

    fn keep(self, place: SetPlace, set: Option<TrackedSet>) {
        self.changed.update(|all| {
            all.retain(|(it, _)| *it != place);
            all.extend(set.map(|set| (place, set)));
        });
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
            Some((place, change(&shown.exercise, set)?))
        });
        if let Some((place, set)) = changed {
            self.keep(place, Some(set));
        }
    }

    /// `saved` at the exercise that the owner went to.
    pub fn at_place(self, saved: &RunningWorkout) -> RunningWorkout {
        match self.went_in(saved) {
            Some(went) => saved.go_to(went.at),
            None => saved.clone(),
        }
    }

    fn went_in(self, saved: &RunningWorkout) -> Option<Went> {
        self.went.get().filter(|it| it.from == *saved)
    }

    /// To an exercise of `saved`, and maybe to one of its sets to correct that. What was typed to
    /// correct another one goes with leaving it.
    pub fn go(self, saved: RunningWorkout, at: usize, correcting: Option<usize>) {
        if let Some(before) = self.went.get_untracked()
            && let Some(set) = before.correcting
        {
            self.keep((before.from.id, before.at, set), None);
        }
        // Nor does a correction begin with what was typed before another device changed the set.
        if let Some(set) = correcting {
            self.keep((saved.id, at, set), None);
        }
        self.went.set(Some(Went {
            from: saved,
            at,
            correcting,
        }));
    }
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
    fn new(saved: &RunningWorkout, tracking: Tracking) -> Option<Self> {
        let workout = tracking.at_place(saved);
        let at = workout.current_at();
        let exercise = workout.current()?.clone();
        let correcting = tracking.went_in(saved).and_then(|it| it.correcting);
        let set = correcting.or_else(|| exercise.next_at()).and_then(|set| {
            let place = (workout.id, at, set);
            let numbers = tracking.of(place).or_else(|| exercise.filled_in(set))?;
            Some((place, numbers))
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
    /// As it is saved. It stays while the page leaves.
    workout: Memo<Option<RunningWorkout>>,
    tracking: Tracking,
    backend: Backend,
    on_finish: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let shown = Memo::new(move |_| Shown::new(workout.get().as_ref()?, tracking));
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
            Some(((_, _, at), _)) => {
                t_string!(i18n, workout.doing, exercise, set = at + 1, sets)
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
        if lost_focus.get() && !busy.get() {
            lost_focus.set(false);
            request_animation_frame(move || {
                if let Some(button) = main_action.get_untracked() {
                    focus(&button);
                }
            });
        }
    });
    let go = move |at, correcting| {
        if let Some(saved) = workout.get_untracked() {
            tracking.go(saved, at, correcting);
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
            let (_, _, set) = place;
            tracking.keep(place, shown.exercise.filled_in(set));
            let workout = shown.workout.with_set_at(set, None);
            backend.act(Action::SaveWorkout(workout));
            lost_focus.set(true);
        }
    };

    let label = Signal::derive(move || {
        let words = shown.with(|it| {
            let shown = it.as_ref()?;
            Some(match shown.set {
                Some(((_, _, at), _)) if shown.is_correcting => {
                    t_string!(i18n, workout.save_set, set = at + 1)
                }
                Some(((_, _, at), _)) if shown.exercise.sets.len() > 1 => {
                    t_string!(i18n, workout.set_done, set = at + 1)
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
    let go_on = move |_| {
        let Some(shown) = shown.get_untracked() else {
            return;
        };
        let workout = &shown.workout;
        match shown.set {
            // Nothing to save.
            Some(((_, _, set), numbers))
                if shown.is_correcting && shown.exercise.filled_in(set) == Some(numbers) =>
            {
                go(shown.at, None);
            }
            Some(((_, _, set), numbers)) => {
                backend.act(Action::SaveWorkout(if shown.is_correcting {
                    workout.with_set_at(set, Some(numbers))
                } else {
                    workout.with_set(numbers)
                }));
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
            <Circles shown busy go />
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
                            <Neighbour is_back=true shown busy go lost_focus />
                            <Neighbour is_back=false shown busy go lost_focus />
                        </div>
                    }
                }
            >
                <ActionPair>
                    <QuietAction
                        label=t_string!(i18n, workout.take_back)
                        disabled=busy
                        on_tap=take_back
                    />
                    <QuietAction
                        label=t_string!(i18n, workout.leave_set)
                        disabled=busy
                        on_tap=leave_set
                    />
                </ActionPair>
            </Show>
        </div>
        <Dock>
            <MainAction label disabled=busy on_tap={go_on} {..} node_ref=main_action />
        </Dock>
    }
}

/// The sets of the exercise. A tap on one that is done corrects it, and one more leaves it so.
#[component]
fn Circles(
    shown: Memo<Option<Shown>>,
    busy: RwSignal<bool>,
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
            shown.set.map(|((_, _, set), _)| set)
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
                disabled=busy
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
    busy: RwSignal<bool>,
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
                disabled=busy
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
            let (workout, at, set) = shown.set?.0;
            let adds_one = tracking
                .adds_weight
                .with(|all| all.contains(&(workout, at)));
            Some(shown.exercise.shows_weight(set) || adds_one)
        });
        is_shown.unwrap_or(false)
    });
    let is_offered = Memo::new(move |_| {
        !is_shown.get()
            && shown.with(|it| it.as_ref().is_some_and(|it| it.exercise.can_have_weight()))
    });
    let card = NodeRef::<html::Div>::new();
    let add = move |_| {
        if let Some((workout, at, _)) = shown.with_untracked(|it| Some(it.as_ref()?.set?.0)) {
            tracking.adds_weight.update(|all| all.push((workout, at)));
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
