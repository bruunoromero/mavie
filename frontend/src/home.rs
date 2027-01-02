//! The home: Mavie where the day has brought them, and a panel with the one thing to do.

use crate::{
    api::ApiError,
    app::Backend,
    celebrations::Celebrations,
    clock::{clock_time, now},
    components::{
        ActionPair, Choice, HeaderDismiss, Icon, IconButton, MainAction, Message, QuietAction,
        ShortChoices, UndoPill,
    },
    confirmation::{Confirmation, ConfirmationButton},
    days::TodaysTime,
    flowers::{FlowersInWords, Petals, opened_in_words},
    foot::Foot,
    fuel_editor::focus,
    i18n::*,
    meals::{self, MealsSheet},
    motion::Pose,
    no_screen::{NoScreen, SignIn, waiting_pose},
    notifications::Notifications,
    notifications_view::PushInvitationView,
    pages::Pages,
    panel::Panel,
    places::Place,
    problem::Problem,
    proposal::ProposalCard,
    scene::Scene,
    setting_fields::Changes,
    status_bar::TopEdge,
    tour::Tour,
    vacation::day_in_words,
    welcome::{self, AskWeekActions, WelcomeActions},
    workout::{StartSheet, suggestion_words},
};
use jiff::{
    Zoned,
    civil::{Date, Time},
};
use leptos::{html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Celebration, Habit, InBloom, MealView, Mood, MovementPlace, Page, PushTrouble,
    RunningWorkout, Screen, Situation, Sky, Suggestion, Undo, WelcomeStep, day_of,
};

/// What the panel is about.
#[derive(Clone, PartialEq)]
enum Subject {
    /// Nobody is signed in.
    SignIn,
    /// Still loading, if there is no problem.
    NoScreen(Option<Problem>),
    Today(Box<Today>),
}

/// What the owner asked the panel for, in place of what the situation says. Any other
/// situation ends it, be it by their answer or by the time, and so does a tapped push.
/// An answer that wasn't saved doesn't.
#[derive(Clone, Copy, PartialEq)]
enum Detour {
    /// To say what is different today. It stays as it was until they do.
    ChangeToday,
    /// To pick a time on a free day.
    PickTime,
    /// To say what fits better, because they can't right now.
    CannotNow,
}

/// What the panel says and offers, now that it is known what the owner asked for.
#[derive(Clone, Copy, PartialEq)]
enum Topic {
    Now(Situation),
    /// From this situation.
    ChangeToday(Situation),
    /// From a free day.
    PickTime,
    /// From this situation.
    CannotNow(Situation),
}

/// What ends a [`Detour`] once it is another.
#[derive(Clone, Copy, PartialEq)]
struct LastKnown {
    day: Date,
    situation: Situation,
    /// A Comeback stays one with another time.
    time: Option<Time>,
}

/// What VoiceOver says by itself.
#[derive(Clone, Default, PartialEq)]
struct Spoken {
    /// What the home was about at first.
    first: Option<Topic>,
    /// Whether it was about anything else since.
    is_new: bool,
    words: Option<String>,
}

/// What the home has to say and offer today.
#[derive(Clone, PartialEq)]
struct Today {
    habit: Habit,
    day: Date,
    topic: Topic,
    /// Whether Mavie will call the owner at the time of today.
    promises_nudge: bool,
    /// When Mavie calls again after "later", if they do.
    calls_again_at: Option<Time>,
    /// Whether Mavie is glad to have the owner back from a Vacation.
    greets_back: bool,
    /// Whether the time has come, now that Mavie calls.
    time_came: bool,
    /// Whether Mavie offers to call again after "later".
    can_call_later: bool,
    /// Whether any time is left to pick today.
    has_time_left: bool,
    /// Another time for today, where nothing else names it.
    new_time: Option<Time>,
    /// The note that a Comeback leads with.
    comeback_note: Option<String>,
    /// What Mavie leads with.
    suggestion: Suggestion,
    /// Where Mavie moves with the owner while a Workout runs.
    workout_place: MovementPlace,
    /// The Routine that it follows.
    workout_routine: Option<String>,
    /// How the check-in was celebrated, if there is one.
    celebration: Option<Celebration>,
    /// What can be taken back, if anything made the day count.
    undo: Option<Undo>,
    /// The flower that it opened.
    opened: Option<InBloom>,
    problem: Option<Problem>,
}

impl Today {
    /// What the owner sets in the welcome, or when Mavie asks for their days, must not build anew
    /// the fields that they set it in.
    fn without_times(self) -> Self {
        Self {
            can_call_later: false,
            has_time_left: false,
            ..self
        }
    }
}

/// It stays below an open page, out of reach.
///
/// `trouble` is the warning that every page shows when pushes stopped.
#[component]
pub fn Home(
    time: ReadSignal<Zoned>,
    #[prop(into)] sky: Signal<Sky>,
    backend: Backend,
    notifications: Notifications,
    changes: Changes,
    pages: Pages,
    is_covered: Memo<bool>,
    #[prop(into)] trouble: ViewFn,
    /// What that warning is about.
    push_trouble: Memo<Option<PushTrouble>>,
    /// Loads the screen again.
    retry: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let is_about_meals = Memo::new(move |_| pages.current() == Page::Meals);
    let has_screen = Memo::new(move |_| screen.with(Option::is_some));
    let meals = Memo::new(move |_| {
        time.track();
        screen.with(|screen| screen.as_ref()?.meals(&now()))
    });
    let active_meals = Memo::new(move |_| {
        if !is_about_meals.get() || is_covered.get() {
            return None;
        }
        meals.get()
    });
    let is_meals_open = Memo::new(move |_| active_meals.get().is_some());
    // Whether today counted when the owner asked for the sheet. It closes once that changes.
    let wants_start = RwSignal::new(None::<bool>);
    let is_starting = Memo::new(move |_| {
        time.track();
        let can_start = |screen: &Screen| {
            wants_start.get() == Some(screen.checked_in) && screen.can_start_workout(&now())
        };
        let can_start = screen.with(|screen| screen.as_ref().is_some_and(can_start));
        can_start && !is_covered.get() && !is_meals_open.get()
    });
    // It goes at once, and comes back another time if that couldn't be saved.
    let has_ended_tour = RwSignal::new(false);
    let is_touring = Memo::new(move |_| {
        let is_due = screen.with(|screen| screen.as_ref().is_some_and(Screen::is_tour_due));
        is_due && !has_ended_tour.get() && !is_covered.get() && !is_meals_open.get()
    });
    let end_tour = Callback::new(move |()| has_ended_tour.set(true));
    // A request that runs, as on opening the app, would drop it.
    Effect::new(move |was_sent: Option<bool>| {
        let is_sent = was_sent == Some(true);
        if is_sent || !has_ended_tour.get() || busy.get() {
            return is_sent;
        }
        backend.act(Action::EndTour);
        true
    });
    let is_elsewhere = Memo::new(move |_| {
        is_covered.get() || is_meals_open.get() || is_starting.get() || is_touring.get()
    });
    // Its page is about to leave, once a Workout was finished there.
    let is_finishing = Memo::new(move |_| pages.current() == Page::Workout);
    let celebrations = Celebrations::new(backend.celebration, is_elsewhere, is_finishing);
    // The welcome comes before all that the home has besides.
    let has_day =
        Memo::new(move |_| screen.with(|it| it.as_ref().is_some_and(|it| it.welcome.is_none())));
    let speaks_of_pushes =
        Memo::new(move |_| screen.with(|it| it.as_ref().is_none_or(Screen::speaks_of_pushes)));
    let has_icons = Memo::new(move |_| has_day.get() && !is_covered.get());
    let mood = Memo::new(move |_| {
        time.track();
        screen.with(|screen| Some(screen.as_ref()?.mood(&now())))
    });
    let is_inviting = Memo::new(move |_| {
        let mood = mood.get();
        let is_on_vacation =
            screen.with(|screen| screen.as_ref().is_some_and(Screen::is_on_vacation));
        speaks_of_pushes.get()
            && mood.is_some_and(|mood| notifications.is_invitation_due(mood, is_on_vacation))
    });
    let situation = Memo::new(move |_| {
        // It changes with nothing but the screen and this.
        time.track();
        screen.with(|screen| Some(screen.as_ref()?.situation(&now())))
    });
    let detour = RwSignal::new(None);
    // While the screen is loaded again, what it said before still counts.
    let last_known = Memo::new(move |before: Option<&Option<LastKnown>>| {
        let situation = situation.get();
        let known = screen.with(|screen| {
            let screen = screen.as_ref()?;
            Some(LastKnown {
                day: screen.day,
                situation: situation?,
                time: screen.time(),
            })
        });
        known.or(before.copied().flatten())
    });
    Effect::new(move |_| {
        last_known.track();
        pages.tapped.track();
        detour.set(None);
    });
    let picked = RwSignal::new(None::<Time>);
    Effect::new(move |before: Option<Option<Detour>>| {
        let detour = detour.get();
        if before.is_some_and(|before| before != detour) {
            picked.set(None);
            changes.set_typed(false);
        }
        detour
    });
    Effect::new(move |_| {
        if is_about_meals.get() && has_screen.get() && meals.get().is_none() {
            pages.replace(Page::Home);
        }
    });
    let is_changing_meals = meals::changing(backend, pages);
    // Only what the message depends on, so that it stays put when the same comes again.
    let subject = Memo::new(move |_| {
        time.track();
        // A save failure while the Meals half sheet is open belongs to that sheet, not Movement.
        let problem = problem.get().filter(|_| !is_meals_open.get());
        let situation = situation.get();
        screen.with(|screen| match screen.as_ref().zip(situation) {
            Some((screen, situation)) => {
                let now = now();
                let has_time_left = screen.suggested_time(screen.day, &now).is_some();
                let topic = match detour.get() {
                    Some(Detour::ChangeToday) if screen.can_change_today(&now) => {
                        Topic::ChangeToday(situation)
                    }
                    Some(Detour::PickTime) if situation == Situation::FreeDay && has_time_left => {
                        Topic::PickTime
                    }
                    Some(Detour::CannotNow) if situation.has_ways_out() => {
                        Topic::CannotNow(situation)
                    }
                    _ => Topic::Now(situation),
                };
                let today = Today {
                    habit: screen.habit,
                    day: screen.day,
                    topic,
                    promises_nudge: screen.promises_nudge(push_trouble.get(), &now),
                    calls_again_at: screen.calls_again_at(push_trouble.get(), &now),
                    greets_back: screen.greets_back(&now),
                    time_came: screen.time_came(&now),
                    can_call_later: screen.can_call_later(push_trouble.get(), &now),
                    has_time_left,
                    new_time: screen.new_time(&now),
                    comeback_note: screen.comeback_note(&now).map(str::to_owned),
                    suggestion: screen.suggestion(),
                    workout_place: screen.workout_place(),
                    workout_routine: screen
                        .workout(&now)
                        .and_then(RunningWorkout::routine_name)
                        .map(str::to_owned),
                    celebration: screen.todays_celebration(),
                    undo: screen.undo(),
                    opened: screen.opened_today(),
                    problem,
                };
                Subject::Today(Box::new(match situation {
                    Situation::Welcome(_) | Situation::AskWeek => today.without_times(),
                    _ => today,
                }))
            }
            None if problem == Some(Problem::NoScreen(ApiError::SignedOut)) => Subject::SignIn,
            None => Subject::NoScreen(problem),
        })
    });
    let topic = Memo::new(move |_| match subject.get() {
        Subject::Today(today) => Some(today.topic),
        Subject::SignIn | Subject::NoScreen(_) => None,
    });
    let proposal = Memo::new(move |_| {
        time.track();
        // Anything else the owner asked for comes first.
        if !matches!(topic.get(), Some(Topic::Now(_))) {
            return None;
        }
        screen.with(|screen| screen.as_ref()?.proposal(&now()))
    });
    let flowers = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().map(Screen::flowers).unwrap_or_default())
    });
    let in_bloom = Memo::new(move |_| screen.with(|screen| screen.as_ref()?.in_bloom()));
    let place = Memo::new(move |shown: Option<&Place>| {
        if is_meals_open.get() {
            return Place::Hill;
        }
        match subject.get() {
            Subject::SignIn => Place::Hill,
            // Mavie stays where they are while the screen is loaded again, but not into another
            // day.
            Subject::NoScreen(_) => {
                let day = last_known.get().map(|it| it.day);
                let is_today = day == Some(day_of(&now()));
                shown.copied().filter(|_| is_today).unwrap_or_default()
            }
            Subject::Today(today) => match today.topic {
                Topic::Now(Situation::Workout) => Place::to_move(today.workout_place),
                Topic::Now(Situation::Vacation(_)) => Place::Beach,
                Topic::Now(_) | Topic::ChangeToday(_) | Topic::PickTime | Topic::CannotNow(_) => {
                    Place::Hill
                }
            },
        }
    });
    let edge = expect_context::<TopEdge>();
    Effect::new(move |_| edge.place.set(place.get()));
    let way_to_meals = Memo::new(move |_| {
        time.track();
        screen.with(|screen| screen.as_ref()?.way_to_meals(&now()))
    });
    let note = Memo::new(move |_| {
        time.track();
        // Then they decide what to do instead.
        if matches!(topic.get(), Some(Topic::CannotNow(_))) {
            return None;
        }
        screen.with(|screen| Some(screen.as_ref()?.note_of_day(&now())?.to_owned()))
    });

    let pose = Memo::new(move |_| {
        if let Some(view) = active_meals.get() {
            let shown = if is_changing_meals.get() {
                MealView::Question
            } else {
                view
            };
            return meals::pose(shown);
        }
        let situation = match subject.get() {
            Subject::SignIn => return Pose::Waving,
            Subject::NoScreen(problem) => return waiting_pose(sky.get(), problem),
            Subject::Today(today) => match today.topic {
                Topic::Now(situation) | Topic::ChangeToday(situation) => situation,
                Topic::PickTime => Situation::FreeDay,
                Topic::CannotNow(_) => return Pose::Sitting,
            },
        };
        match situation {
            Situation::Vacation(_) if mood.get() == Some(Mood::Asleep) => Pose::Sleeping,
            Situation::Night => Pose::Sleeping,
            Situation::Moved => Pose::ArmsUp,
            Situation::Welcome(WelcomeStep::About) | Situation::Comeback | Situation::GetUp => {
                Pose::Waving
            }
            Situation::Workout => Pose::Standing,
            _ if is_inviting.get() => Pose::Waving,
            Situation::Vacation(_) | Situation::AskWeek | Situation::Later | Situation::Skipped => {
                Pose::Sitting
            }
            Situation::Welcome(_) | Situation::Planned(_) | Situation::FreeDay => Pose::Standing,
        }
    });
    // The answers go away under the finger, so VoiceOver must say what comes in their place. The
    // first words of all are there to be found, like any others.
    let spoken = Memo::new(move |before: Option<&Spoken>| match subject.get() {
        Subject::Today(today) => {
            let first = before.and_then(|it| it.first).unwrap_or(today.topic);
            let is_new = before.is_some_and(|it| it.is_new) || first != today.topic;
            // What went wrong is said on its own.
            let is_said = is_new && today.problem.is_none();
            let words = is_said.then(|| match words(i18n, &today) {
                (title, Some(lead)) => format!("{title} {lead}"),
                (title, None) => title,
            });
            Spoken {
                first: Some(first),
                is_new,
                words,
            }
        }
        Subject::SignIn | Subject::NoScreen(_) => Spoken {
            words: None,
            ..before.cloned().unwrap_or_default()
        },
    });
    let undoing = Undoing {
        asks: RwSignal::new(false),
        button: NodeRef::new(),
    };
    let undo = Memo::new(move |_| screen.with(|screen| screen.as_ref()?.undo()));
    // The question was about something else then, or can't be seen.
    Effect::new(move |_| {
        undo.track();
        is_elsewhere.track();
        topic.track();
        undoing.asks.set(false);
    });
    let message = move || match subject.get() {
        Subject::SignIn => view! { <SignIn /> }.into_any(),
        Subject::NoScreen(problem) => view! { <NoScreen problem busy retry /> }.into_any(),
        Subject::Today(today) => {
            let trouble = today.problem.and_then(|problem| problem.words(i18n));
            let is_alert = trouble.is_some();
            let (title, lead) = match trouble {
                Some((title, lead)) => says(title, lead),
                None => words(i18n, &today),
            };
            // What went wrong takes the place of all that Mavie says, and only the Comeback itself
            // leads with the note.
            let has_quote = !is_alert && today.topic == Topic::Now(Situation::Comeback);
            let quote = today.comeback_note.clone().filter(|_| has_quote);
            let lead = lead.map(IntoAny::into_any);
            let trailing = header_action(i18n, &today, backend, detour, undoing);
            let has_fields = matches!(
                today.topic,
                Topic::Now(Situation::Welcome(_) | Situation::AskWeek)
                    | Topic::ChangeToday(_)
                    | Topic::PickTime
            );
            let said = has_fields.then(|| title.clone());
            let ways = Ways {
                detour,
                picked,
                wants_start,
            };
            let actions = actions(i18n, *today, backend, changes, ways, pages);
            view! {
                <Message title trailing quote lead is_alert attr:data-said=said>
                    {actions}
                </Message>
            }
            .into_any()
        }
    };

    let picture = NodeRef::new();
    // What comes next isn't known yet, so nothing moves before it is.
    let is_loading = Memo::new(move |_| subject.with(|it| *it == Subject::NoScreen(None)));
    let said = view! {
        {message}
        <Show when=move || has_screen.get()>
            <ProposalCard proposal message=topic backend pages />
        </Show>
    };

    view! {
        <main
            id="home"
            class="isolate mx-auto flex min-h-dvh max-w-app flex-col overflow-clip"
            inert=is_elsewhere
            on:pointerdown:capture=move |_| celebrations.touched()
            on:click:capture=move |tap| celebrations.tapped(&tap)
        >
            <Scene sky pose place flowers celebration=celebrations.playing is_covered picture>
                <Show when=move || has_icons.get()>
                    // Keeps clear of Mavie's waving arm on 375px phones while padding the glass.
                    <nav class="absolute top-[calc(env(safe-area-inset-top)+--spacing(2.5))] right-2.5 flex gap-1.5">
                        <IconButton
                            attr:data-tour="notes"
                            class="glass"
                            icon=Icon::Notes
                            label=t_string!(i18n, fuel.title)
                            on_tap=move |_| pages.open(Page::Fuel)
                        />
                        <IconButton
                            attr:data-tour="workout_plan"
                            class="glass"
                            icon=Icon::WorkoutPlan
                            label=t_string!(i18n, workout_plan.title)
                            on_tap=move |_| pages.open(Page::WorkoutPlan)
                        />
                        <IconButton
                            attr:data-tour="settings"
                            class="glass"
                            icon=Icon::Settings
                            label=t_string!(i18n, settings.title)
                            on_tap=move |_| pages.open(Page::Settings)
                        />
                    </nav>
                </Show>
                <Show when=move || place.get() == Place::Hill>
                    {move || in_bloom.get().map(|in_bloom| view! { <FlowersInWords in_bloom /> })}
                </Show>
                // Below the icons, and leaves room for Mavie: with a banner, the least they have.
                <div class="relative mx-3 mt-[calc(env(safe-area-inset-top)+--spacing(15.5))] mb-mavie grid gap-2.5 has-data-banner:mb-52">
                    <div class="empty:hidden *:animate-rise">
                        <Show when=move || speaks_of_pushes.get()>
                            {
                                let trouble = trouble.clone();
                                move || trouble.run()
                            }
                        </Show>
                        <Show when=move || is_inviting.get()>
                            <PushInvitationView notifications />
                        </Show>
                    </div>
                    {move || {
                        note.get().map(|text| {
                            view! {
                                <button
                                    data-sky-note=""
                                    class="pressable flex min-h-11 w-full items-start gap-2.5 rounded-card border border-sky-note-line bg-sky-note px-4 py-3 text-left text-on-sky backdrop-blur-sky-note"
                                    on:click=move |_| pages.open(Page::Fuel)
                                >
                                    <SkyNoteFlower />
                                    <span class="line-clamp-3 min-w-0 grow wrap-anywhere text-body font-medium text-pretty">
                                        {t!(i18n, fuel.quote, text)}
                                    </span>
                                </button>
                            }
                        })
                    }}
                </div>
            </Scene>
            <p role="status" class="sr-only">
                {move || spoken.get().words}
            </p>
            <Panel picture keeps_height=is_loading message=said.into_any()>
                <Show when=move || has_day.get()>
                    <Foot backend way_to_meals is_changing_meals pages />
                </Show>
            </Panel>
        </main>
        <MealsSheet view=active_meals backend is_changing=is_changing_meals pages />
        <StartSheet is_open=is_starting is_wanted=wants_start backend pages />
        <UndoQuestion undoing undo backend />
        <Tour is_open=is_touring on_end=end_tour />
    }
}

/// Taking back what made today count. It asks first if sets go with it.
#[derive(Clone, Copy)]
struct Undoing {
    asks: RwSignal<bool>,
    button: NodeRef<html::Button>,
}

#[component]
fn UndoQuestion(undoing: Undoing, undo: Memo<Option<Undo>>, backend: Backend) -> impl IntoView {
    let i18n = use_i18n();
    let Undoing { asks, button } = undoing;
    let keep = move |()| {
        asks.set(false);
        if let Some(button) = button.get_untracked() {
            focus(&button);
        }
    };
    let take_back = move |_| {
        asks.set(false);
        if let Some(undo) = undo.get_untracked() {
            backend.act(undo.action);
        }
    };
    view! {
        <Confirmation
            open=asks
            source=button
            title=t_string!(i18n, check_in.undo_question)
            go_on_label=t_string!(i18n, check_in.keep)
            on_go_on=keep
        >
            <ConfirmationButton
                label=t_string!(i18n, check_in.undo_workout)
                is_destructive=true
                on_tap=take_back
            />
        </Confirmation>
    }
}

/// The tiny coral flower beside the Note of the Day in the sky.
#[component]
fn SkyNoteFlower() -> impl IntoView {
    view! {
        <svg class="mt-0.75 size-4 shrink-0" viewBox="-17 -20 34 36" aria-hidden="true">
            <g class="fill-action">
                <Petals />
            </g>
            <circle class="fill-mavie-body" r="6" />
        </svg>
    }
}

/// What Mavie says when nothing is wrong.
fn words(i18n: I18nContext<Locale>, today: &Today) -> (String, Option<String>) {
    let (title, lead) = words_of_topic(i18n, today);
    if !today.greets_back || !matches!(today.topic, Topic::Now(_)) {
        return (title, lead);
    }
    // The greeting takes the place of the title, which may be what names the time.
    let lead = match today.topic {
        Topic::Now(Situation::Planned(_)) => Some(title),
        _ => lead,
    };
    (t_string!(i18n, vacation.greeting).to_owned(), lead)
}

/// The same without a greeting after a Vacation.
fn words_of_topic(i18n: I18nContext<Locale>, today: &Today) -> (String, Option<String>) {
    let situation = match today.topic {
        Topic::Now(situation) => situation,
        Topic::ChangeToday(_) => {
            let lead = t_string!(i18n, today.changing_lead);
            return says(t_string!(i18n, today.changing), lead);
        }
        Topic::PickTime => {
            let lead = t_string!(i18n, today.picking_lead);
            return says(t_string!(i18n, today.picking), lead);
        }
        Topic::CannotNow(_) => {
            let lead = t_string!(i18n, time_to_move.what_instead);
            return says(t_string!(i18n, time_to_move.no_problem), lead);
        }
    };
    let (title, lead) = match situation {
        Situation::Welcome(step) => welcome::words(i18n, step),
        Situation::AskWeek => (
            t_string!(i18n, welcome.movement_days),
            t_string!(i18n, days.ask_lead),
        ),
        Situation::Planned(at) => {
            let lead = if today.promises_nudge {
                t_string!(i18n, today.planned_nudged_lead)
            } else {
                t_string!(i18n, today.planned_lead)
            };
            return says(t_string!(i18n, today.planned, time = clock_time(at)), lead);
        }
        Situation::Comeback => {
            let mut lead = suggestion_words(i18n, &today.suggestion);
            if today.comeback_note.is_some() {
                lead = format!("{} {lead}", t_string!(i18n, comeback.written));
            }
            if let Some(at) = today.new_time {
                let planned = t_string!(i18n, today.planned, time = clock_time(at));
                lead = format!("{lead} {planned}.");
            }
            return says(t_string!(i18n, comeback.title), lead);
        }
        Situation::GetUp => {
            let title = if today.time_came {
                t_string!(i18n, time_to_move.time)
            } else {
                t_string!(i18n, time_to_move.almost_time)
            };
            (title, t_string!(i18n, time_to_move.get_up))
        }
        Situation::Later => {
            let title = t_string!(i18n, time_to_move.agreed);
            return match today.calls_again_at {
                Some(at) => says(
                    title,
                    t_string!(i18n, time_to_move.calls_again, time = clock_time(at)),
                ),
                None => says(title, t_string!(i18n, time_to_move.tell_me)),
            };
        }
        Situation::Workout => {
            let title = t_string!(i18n, workout.running);
            return match &today.workout_routine {
                Some(name) => says(
                    title,
                    t_string!(i18n, workout.running_routine_lead, name = name.as_str()),
                ),
                None => says(title, t_string!(i18n, workout.running_lead)),
            };
        }
        Situation::Skipped => (
            t_string!(i18n, today.skipped),
            t_string!(i18n, today.skipped_lead),
        ),
        Situation::FreeDay => (
            t_string!(i18n, today.free),
            t_string!(i18n, today.free_lead),
        ),
        Situation::Vacation(back) => {
            let day = day_in_words(i18n, back);
            return says(
                t_string!(i18n, vacation.title),
                t_string!(i18n, vacation.lead, day),
            );
        }
        Situation::Night => (
            t_string!(i18n, check_in.night),
            t_string!(i18n, check_in.night_lead),
        ),
        Situation::Moved => {
            let title = match today.celebration {
                Some(Celebration::Leaves) => t_string!(i18n, check_in.celebrated.leaves),
                Some(Celebration::Dance) => t_string!(i18n, check_in.celebrated.dance),
                Some(Celebration::Fireflies) => t_string!(i18n, check_in.celebrated.fireflies),
                Some(Celebration::Birds) => t_string!(i18n, check_in.celebrated.birds),
                Some(Celebration::Somersault) => t_string!(i18n, check_in.celebrated.somersault),
                None => t_string!(i18n, check_in.done),
            };
            let lead = match today.opened {
                Some(in_bloom) => opened_in_words(i18n, in_bloom),
                None => t_string!(i18n, check_in.done_lead).to_owned(),
            };
            return says(title, lead);
        }
    };
    says(title, lead)
}

fn says(title: impl Into<String>, lead: impl Into<String>) -> (String, Option<String>) {
    (title.into(), Some(lead.into()))
}

/// The compact control beside the panel's title: a close button on detours, or the discreet undo
/// pill after a check-in.
fn header_action(
    i18n: I18nContext<Locale>,
    today: &Today,
    backend: Backend,
    detour: RwSignal<Option<Detour>>,
    undoing: Undoing,
) -> Option<AnyView> {
    let busy = backend.busy;
    match today.topic {
        Topic::ChangeToday(_) | Topic::PickTime => Some(
            view! {
                <HeaderDismiss label=t_string!(i18n, today.back) on_tap=move |_| detour.set(None) />
            }
            .into_any(),
        ),
        Topic::CannotNow(_) => Some(
            view! {
                <HeaderDismiss
                    label=t_string!(i18n, time_to_move.back)
                    on_tap=move |_| detour.set(None)
                />
            }
            .into_any(),
        ),
        Topic::Now(Situation::Moved) => {
            let Undo {
                action,
                deletes_sets,
                leaves_another,
            } = today.undo.clone()?;
            // Nothing else tells that undoing did something if the day still counts.
            let label = if leaves_another {
                t_string!(i18n, check_in.undo_last)
            } else {
                t_string!(i18n, check_in.undo)
            };
            let on_tap = move |_| {
                if deletes_sets {
                    undoing.asks.set(true);
                } else {
                    backend.act(action.clone());
                }
            };
            let node_ref = undoing.button;
            Some(view! { <UndoPill label disabled=busy node_ref on_tap /> }.into_any())
        }
        Topic::Now(_) => None,
    }
}

/// Where the actions lead without the backend.
#[derive(Clone, Copy)]
struct Ways {
    detour: RwSignal<Option<Detour>>,
    /// The time for today that the owner picked and didn't save yet.
    picked: RwSignal<Option<Time>>,
    /// See [`StartSheet`].
    wants_start: RwSignal<Option<bool>>,
}

/// What the owner can do about it, also when something is wrong.
fn actions(
    i18n: I18nContext<Locale>,
    today: Today,
    backend: Backend,
    changes: Changes,
    ways: Ways,
    pages: Pages,
) -> AnyView {
    let Ways {
        detour,
        picked,
        wants_start,
    } = ways;
    let Today {
        habit,
        day,
        topic,
        can_call_later,
        has_time_left,
        undo,
        ..
    } = today;
    let busy = backend.busy;
    let counts = undo.is_some();
    let start = move |_| wants_start.set(Some(counts));
    let begin = move || {
        view! { <MainAction label=t_string!(i18n, workout.start) disabled=busy on_tap=start /> }
    };
    let start_early = move || {
        view! {
            <QuietAction label=t_string!(i18n, workout.start_early) disabled=busy on_tap=start />
        }
    };
    let quiet = move |label, action: Action| {
        let on_tap = move |_| backend.act(action.clone());
        view! { <QuietAction label disabled=busy on_tap /> }
    };
    let lead_to = move |label, to| {
        let on_tap = move |_| detour.set(Some(to));
        view! { <QuietAction label disabled=busy on_tap /> }
    };
    let change = move || lead_to(t_string!(i18n, today.change), Detour::ChangeToday);
    let time = move || {
        let back = Callback::new(move |()| detour.set(None));
        view! { <TodaysTime day backend changes picked back /> }
    };
    let short = move |label: &'static str, detail: Option<&'static str>, action: Action| {
        let on_tap = move |_| backend.act(action.clone());
        view! { <Choice is_short=true label detail disabled=busy on_tap /> }
    };
    let change_today = move || {
        view! {
            {has_time_left.then(time)}
            <ShortChoices>
                {short(t_string!(i18n, today.not_today), None, Action::Skip)}
                {short(t_string!(i18n, check_in.moved_already), None, Action::CheckIn(habit))}
            </ShortChoices>
        }
    };
    let ways_out = move || {
        let later = if can_call_later {
            t_string!(i18n, time_to_move.later_called_detail)
        } else {
            t_string!(i18n, time_to_move.later_detail)
        };
        let later = short(
            t_string!(i18n, time_to_move.later),
            Some(later),
            Action::Later,
        );
        let detail = t_string!(i18n, time_to_move.not_today_detail);
        let not_today = t_string!(i18n, today.not_today);
        let not_today = short(not_today, Some(detail), Action::Skip);
        view! {
            <ShortChoices>
                {later} {not_today}
            </ShortChoices>
        }
    };
    let situation = match topic {
        Topic::Now(situation) => situation,
        Topic::ChangeToday(_) => return change_today().into_any(),
        Topic::PickTime => return time().into_any(),
        Topic::CannotNow(_) => return ways_out().into_any(),
    };
    match situation {
        Situation::Welcome(step) => view! { <WelcomeActions step backend changes /> }.into_any(),
        Situation::AskWeek => {
            let start_early = start_early().into_any();
            view! { <AskWeekActions backend changes start_early /> }.into_any()
        }
        Situation::Comeback => view! { {begin()} {change()} }.into_any(),
        Situation::Workout => {
            let on_tap = move |_| pages.open(Page::Workout);
            view! { <MainAction label=t_string!(i18n, workout.go_on) disabled=busy on_tap /> }
                .into_any()
        }
        Situation::Moved => start_early().into_any(),
        Situation::Planned(_) | Situation::Later => {
            view! { <ActionPair>{change()} {start_early()}</ActionPair> }.into_any()
        }
        Situation::GetUp => {
            let cannot = t_string!(i18n, time_to_move.cannot_now);
            view! { {begin()} {lead_to(cannot, Detour::CannotNow)} }.into_any()
        }
        Situation::Skipped => {
            let take_back = quiet(t_string!(i18n, today.take_back), Action::TakeBackSkip);
            view! { <ActionPair>{take_back} {start_early()}</ActionPair> }.into_any()
        }
        Situation::Vacation(_) => {
            let end = quiet(t_string!(i18n, vacation.end), Action::EndVacation);
            view! { <ActionPair>{end} {start_early()}</ActionPair> }.into_any()
        }
        Situation::FreeDay if has_time_left => {
            let pick = lead_to(t_string!(i18n, today.pick), Detour::PickTime);
            view! { <ActionPair>{pick} {start_early()}</ActionPair> }.into_any()
        }
        Situation::FreeDay => start_early().into_any(),
        Situation::Night => begin().into_any(),
    }
}
