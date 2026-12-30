//! A Workout, from the sheet that starts one to the page that it runs on.

use crate::{
    app::Backend,
    clock::now,
    components::{
        BarButton, Dock, Icon, IconButton, MainAction, QuietAction, SettingsAction, SettingsGroup,
        SettingsNav, SettingsSection,
    },
    confirmation::{Confirmation, ConfirmationButton},
    exercises::exercise_name,
    fuel_editor::focus,
    i18n::*,
    keyboard::covered_by_keyboard,
    page_frame::{PAGE_TITLE_ID, PageBody, PageHeader},
    page_gestures::PageGestures,
    pages::Pages,
    problem::ProblemCard,
    random_id::random_id,
    sheet::Sheet,
    workout_sets::{Tracking, WorkoutSets, go},
};
use jiff::Zoned;
use leptos::{html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Habit, Page, Routine, RunningWorkout, Suggestion, TenMinutes, WorkoutExercise,
    WorkoutId,
};

const START_TITLE_ID: &str = "start-sheet-title";
const WHOLE_TITLE_ID: &str = "whole-routine-title";

/// Three buttons have to fit beside each other.
const IN_FULL_BAR: &str = "font-medium @max-[19rem]:px-2.5 @max-[19rem]:text-small";

/// "Treino de hoje": what the owner can start, with what Mavie suggests first. It also leads to the
/// check-in for whoever moved without the app.
///
/// `is_wanted` is `None` unless the owner asked for it, and `is_open` whether it can be, which also
/// closes it at once when it can't any more: only an uncovered home celebrates.
#[component]
pub fn StartSheet(
    is_open: Memo<bool>,
    is_wanted: RwSignal<Option<bool>>,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let Backend { screen, busy, .. } = backend;
    let dialog = NodeRef::<html::Div>::new();
    let on_close = Callback::new(move |()| is_wanted.set(None));
    stay_closed(is_open, pages, move || is_wanted.set(None));

    // Once a screen shows the one that was started here, its page opens.
    let started = StoredValue::new(None::<WorkoutId>);
    Effect::new(move |_| {
        let running = screen.with(|screen| Some(screen.as_ref()?.workout(&now()).map(|it| it.id)));
        // A lost answer is still looked up.
        let Some(running) = running else {
            return;
        };
        let started = started.try_update_value(Option::take).flatten();
        if started.is_some() && started == running && untrack(|| pages.shows_home()) {
            pages.open(Page::Workout);
        }
    });
    let start = move |routine: Option<Routine>| {
        // That tap is dropped.
        if busy.get_untracked() {
            return;
        }
        let id = WorkoutId(random_id());
        started.set_value(Some(id));
        backend.act(Action::StartWorkout { id, routine });
    };
    let moved_already = move |_| backend.act(Action::CheckIn(Habit::Movement));
    // They stay while the sheet leaves.
    let offered = Memo::new(move |before: Option<&(Suggestion, Vec<Routine>, bool)>| {
        let shown = screen.with(|screen| {
            let screen = screen.as_ref().filter(|_| is_open.get())?;
            let others = screen.other_routines().into_iter().cloned().collect();
            Some((screen.suggestion(), others, !screen.checked_in))
        });
        let kept = shown.or_else(|| before.cloned());
        kept.unwrap_or((Suggestion::Anything, Vec::new(), true))
    });
    let content = move || {
        // On a day that counts already, a check-in would change nothing.
        let (suggestion, others, can_check_in) = offered.get();
        let is_routine = matches!(suggestion, Suggestion::Routine(_));
        let first = match suggestion {
            Suggestion::Routine(routine) => {
                view! { <SuggestedRoutine routine busy start /> }.into_any()
            }
            other => view! {
                <p class="text-lead text-pretty">{suggestion_words(i18n, &other)}</p>
                <MainAction
                    label=t_string!(i18n, workout.start)
                    disabled=busy
                    on_tap=move |_| start(None)
                />
            }
            .into_any(),
        };
        let moved_label = t_string!(i18n, check_in.moved_already);
        let others = if is_routine || !others.is_empty() {
            let row = |routine: Routine| {
                let label = routine.name.clone();
                let on_tap = move |_| start(Some(routine.clone()));
                view! { <SettingsNav attr:disabled=busy label on_tap /> }
            };
            let rows = others.into_iter().map(row).collect_view();
            view! {
                <SettingsSection title=t_string!(i18n, workout.or_else)>
                    <SettingsGroup>
                        {rows}
                        {is_routine
                            .then(|| {
                                view! {
                                    <SettingsNav
                                        attr:disabled=busy
                                        label=t_string!(i18n, workout.without_routine)
                                        on_tap=move |_| start(None)
                                    />
                                }
                            })}
                        {can_check_in
                            .then(|| {
                                view! {
                                    <SettingsAction
                                        label=moved_label
                                        disabled=busy
                                        on_tap=moved_already
                                    />
                                }
                            })}
                    </SettingsGroup>
                </SettingsSection>
            }
            .into_any()
        } else {
            can_check_in
                .then(|| {
                    view! { <QuietAction label=moved_label disabled=busy on_tap=moved_already /> }
                })
                .into_any()
        };
        view! { <div class="grid grid-cols-1 gap-3">{first} {others}</div> }
    };
    let title = Signal::derive(move || t_string!(i18n, workout.title).to_owned());
    view! {
        <Sheet is_open title_id=START_TITLE_ID title dialog is_busy=busy on_close>
            {content}
        </Sheet>
    }
}

/// A sheet that was closed for any reason, also by a tapped push, never comes back by itself.
/// `forget` takes back that the owner wanted it.
fn stay_closed(
    is_open: Memo<bool>,
    pages: Pages,
    forget: impl Fn() + Copy + Send + Sync + 'static,
) {
    Effect::new(move |_| {
        if !is_open.get() {
            forget();
        }
    });
    Effect::new(move |_| {
        pages.tapped.track();
        forget();
    });
}

/// What Mavie says about what they suggest.
pub fn suggestion_words(i18n: I18nContext<Locale>, suggestion: &Suggestion) -> String {
    let sentence = match suggestion {
        Suggestion::Routine(routine) => {
            return t_string!(i18n, tiny.routine, name = routine.name.as_str()).to_string();
        }
        Suggestion::Anything => return t_string!(i18n, workout.lead).to_owned(),
        Suggestion::TenMinutes(sentence) => sentence,
    };
    let place = match sentence {
        TenMinutes::EpisodeOrAtHome => t_string!(i18n, tiny.episode_or_at_home),
        TenMinutes::EpisodeOrOutside => t_string!(i18n, tiny.episode_or_outside),
        TenMinutes::TreadmillEpisode => t_string!(i18n, tiny.treadmill_episode),
        TenMinutes::AtHomeOrOutside => t_string!(i18n, tiny.at_home_or_outside),
        TenMinutes::AtHome => t_string!(i18n, tiny.at_home),
        TenMinutes::Outdoors => t_string!(i18n, tiny.outdoors),
        TenMinutes::AtGym => t_string!(i18n, tiny.at_gym),
    };
    format!("{} {place}", t_string!(i18n, tiny.enough))
}

/// The one that Mavie suggests, with what is in it.
#[component]
fn SuggestedRoutine(
    routine: Routine,
    busy: RwSignal<bool>,
    start: impl Fn(Option<Routine>) + Copy + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let names = routine.exercises.iter();
    let names: Vec<_> = names.map(|it| exercise_name(i18n, &it.exercise)).collect();
    let name = routine.name.clone();
    let label = t_string!(i18n, workout.start_routine, name = name.as_str());
    view! {
        <div>
            <h2 class="text-title text-balance wrap-anywhere hyphens-auto">{name}</h2>
            <p class="mt-1.25 text-pretty wrap-anywhere opacity-85">{names.join(", ")}</p>
        </div>
        <MainAction label disabled=busy on_tap=move |_| start(Some(routine.clone())) />
    }
}

/// What the owner sees while a Workout runs. Leaving the page leaves it running, and once none
/// runs, the page leaves by itself.
#[component]
pub fn WorkoutPage(
    time: ReadSignal<Zoned>,
    is_covered: Memo<bool>,
    has_screen: Memo<bool>,
    retry: Callback<()>,
    #[prop(into)] trouble: ViewFn,
    /// In place of what the page says, as long as there is no screen.
    #[prop(into)]
    no_screen: ViewFn,
    tracking: Tracking,
    wants_whole: RwSignal<bool>,
    is_whole_open: Memo<bool>,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let gestures = expect_context::<PageGestures>();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let running = Memo::new(move |_| {
        time.track();
        screen.with(|screen| screen.as_ref()?.workout(&now()).cloned())
    });
    // What the page shows, also while it leaves.
    let shown = Memo::new(move |before: Option<&Option<RunningWorkout>>| {
        running.get().or_else(|| before.cloned().flatten())
    });
    let has_exercises =
        Memo::new(move |_| shown.with(|it| it.as_ref().is_some_and(|it| !it.exercises.is_empty())));
    Effect::new(move |was_running: Option<bool>| {
        let was_running = was_running.unwrap_or(false);
        let is_running = running.with(Option::is_some);
        if is_running || !has_screen.get() {
            return is_running || was_running;
        }
        if was_running {
            gestures.close_all();
        } else {
            // The address was that of one from before.
            pages.close_all();
        }
        false
    });
    let position = Memo::new(move |_| {
        let position = shown.with(|it| {
            let workout = it.as_ref()?;
            Some((workout.current_at() + 1, workout.exercises.len()))
        });
        position.unwrap_or_default()
    });
    // With large text the owner may leave an exercise from below its name.
    let to_top = Trigger::new();
    Effect::new(move |was: Option<(usize, usize)>| {
        let is = position.get();
        if was.is_some_and(|was| was != is) {
            to_top.notify();
        }
        is
    });
    let act = move |action: fn(RunningWorkout) -> Action| {
        if let Some(running) = running.get_untracked() {
            backend.act(action(running));
        }
    };
    let finish = move || {
        act(|RunningWorkout { id, day, .. }| Action::FinishWorkout { id, day });
    };

    let confirm_discard = RwSignal::new(false);
    let discard_button = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        // With a Routine it is asked in the sheet, and goes with that.
        let is_gone = has_exercises.get() && !is_whole_open.get();
        if is_covered.get() || running.with(Option::is_none) || is_gone {
            confirm_discard.set(false);
        }
    });
    let discard = move |_| {
        confirm_discard.set(false);
        wants_whole.set(false);
        act(|running| running.discard());
    };
    let keep_going = Callback::new(move |()| {
        confirm_discard.set(false);
        if let Some(button) = discard_button.get_untracked() {
            focus(&button);
        }
    });

    let covered = covered_by_keyboard();
    Effect::new(move |_| {
        if covered.get().below > 0. {
            // Once the page has made room for the keyboard.
            request_animation_frame(|| {
                if let Some(field) = document().active_element() {
                    field.scroll_into_view();
                }
            });
        }
    });

    let shown_problem = Signal::derive(move || problem.get().filter(|_| has_screen.get()));
    let content = move || {
        if !has_screen.get() {
            return no_screen.run();
        }
        if has_exercises.get() {
            return view! {
                <WorkoutSets
                    workout=shown
                    tracking
                    backend
                    on_finish=Callback::new(move |()| finish())
                />
            }
            .into_any();
        }
        view! {
            <div class="my-auto shrink-0 py-6 text-center">
                <h1 id=PAGE_TITLE_ID class="text-title text-balance wrap-anywhere hyphens-auto">
                    {t_string!(i18n, workout.at_your_pace)}
                </h1>
                <p class="mt-1.25 text-lead text-pretty opacity-85">
                    {t_string!(i18n, workout.running_lead)}
                </p>
            </div>
            <Dock>
                <MainAction
                    label=t_string!(i18n, workout.finish)
                    disabled=busy
                    on_tap=move |_| finish()
                />
            </Dock>
        }
        .into_any()
    };
    let room = |covered: f64| format!("{covered}px");
    view! {
        <div class="shrink-0" style:height=move || room(covered.get().above)></div>
        <PageHeader class="flex items-center justify-between gap-2 px-5">
            <IconButton
                class="glass"
                icon=Icon::Down
                label=t_string!(i18n, workout.to_home)
                on_tap=move |_| gestures.close_all()
            />
            <Show when=move || has_screen.get()>
                <Show
                    when=move || has_exercises.get()
                    fallback=move || {
                        view! {
                            <IconButton
                                attr:disabled=busy
                                attr:aria-haspopup="dialog"
                                node_ref=discard_button
                                class="glass"
                                icon=Icon::Discard
                                label=t_string!(i18n, workout.discard)
                                on_tap=move |_| confirm_discard.set(true)
                            />
                        }
                    }
                >
                    <BarButton
                        attr:aria-haspopup="dialog"
                        attr:aria-label=move || {
                            let (at, count) = position.get();
                            t_string!(i18n, workout.whole, at, count)
                        }
                        class=IN_FULL_BAR
                        label=move || {
                            let (at, count) = position.get();
                            t_string!(i18n, workout.position, at, count)
                        }
                        on_tap=move |_| wants_whole.set(true)
                    />
                    <BarButton
                        class=IN_FULL_BAR
                        label=t_string!(i18n, workout.finish)
                        disabled=busy
                        on_tap=move |_| finish()
                    />
                </Show>
            </Show>
        </PageHeader>
        <ProblemCard problem=shown_problem busy retry />
        <PageBody is_covered has_screen to_top=Some(to_top)>
            {move || trouble.run()}
            {content}
        </PageBody>
        // The bar and the button for a set stay in reach while the owner types a weight.
        <div class="shrink-0" style:height=move || room(covered.get().below)></div>
        <WholeRoutine
            workout=shown
            tracking
            is_open=is_whole_open
            is_wanted=wants_whole
            backend
            discard_button
            on_discard=move || confirm_discard.set(true)
            pages
        />
        <Confirmation
            open=confirm_discard
            source=discard_button
            title=t_string!(i18n, workout.discard_question)
            go_on_label=t_string!(i18n, workout.keep_going)
            on_go_on=keep_going
        >
            <ConfirmationButton
                label=t_string!(i18n, workout.discard_action)
                is_destructive=true
                on_tap=discard
            />
        </Confirmation>
    }
}

/// All exercises of the Workout, with how many sets of each are done. A tap leads to one.
#[component]
fn WholeRoutine(
    workout: Memo<Option<RunningWorkout>>,
    tracking: Tracking,
    is_open: Memo<bool>,
    is_wanted: RwSignal<bool>,
    backend: Backend,
    /// The one here, out of which the question comes.
    discard_button: NodeRef<html::Button>,
    on_discard: impl Fn() + Copy + Send + Sync + 'static,
    pages: Pages,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let dialog = NodeRef::<html::Div>::new();
    stay_closed(is_open, pages, move || is_wanted.set(false));
    let title = Signal::derive(move || {
        workout.with(|it| {
            let name = it.as_ref().and_then(RunningWorkout::routine_name);
            name.unwrap_or_default().to_owned()
        })
    });
    let rows = move || {
        let exercises = workout.with(|it| it.as_ref().map(|it| it.exercises.clone()));
        let row = |(at, it): (usize, WorkoutExercise)| {
            let on_tap = move |_| {
                if let Some(workout) = workout.get_untracked() {
                    go(backend, tracking, &workout, at, None);
                }
                is_wanted.set(false);
            };
            view! {
                <SettingsNav label=exercise_name(i18n, &it.exercise) on_tap>
                    {t_string!(i18n, workout.position, at = it.count_done(), count = it.sets.len())}
                </SettingsNav>
            }
        };
        let exercises = exercises.unwrap_or_default().into_iter();
        exercises.enumerate().map(row).collect_view()
    };
    view! {
        <Sheet
            is_open
            title_id=WHOLE_TITLE_ID
            title
            dialog
            // Going to an exercise waits for nothing.
            is_busy=RwSignal::new(false)
            on_close=Callback::new(move |()| is_wanted.set(false))
        >
            <div class="grid grid-cols-1 gap-7">
                <SettingsGroup>{rows}</SettingsGroup>
                <SettingsGroup>
                    <SettingsAction
                        label=t_string!(i18n, workout.discard)
                        is_destructive=true
                        disabled=busy
                        on_tap=move |_| on_discard()
                        {..}
                        node_ref=discard_button
                        aria-haspopup="dialog"
                    />
                </SettingsGroup>
            </div>
        </Sheet>
    }
}
