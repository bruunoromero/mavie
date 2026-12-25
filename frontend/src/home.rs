//! The home: Mavie on the hill, and a sheet with the one thing to do.

use crate::{
    api::ApiError,
    app::Backend,
    celebrations::Celebrations,
    clock::now,
    components::{ActionPair, Icon, IconButton, MainAction, Message, QuietAction, Quote, Sheet},
    i18n::*,
    motion::Pose,
    no_screen::{NoScreen, Welcome, waiting_pose},
    notifications::Notifications,
    notifications_view::PushInvitationView,
    pages::Pages,
    problem::Problem,
    scene::Scene,
    slots::{Slots, start},
};
use jiff::{Zoned, civil::Date};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Answer, Celebration, DayKind, Habit, MovementSlot, Page, PushTrouble, Screen,
    Situation, Sky, mood,
};

/// What the sheet is about.
#[derive(Clone, PartialEq)]
enum Subject {
    Welcome,
    /// Still loading, if there is no problem.
    NoScreen(Option<Problem>),
    Today(Today),
}

/// What the home has to say and offer today.
#[derive(Clone, PartialEq)]
struct Today {
    habit: Habit,
    day: Date,
    situation: Situation,
    /// Whether Mavie will call the owner for the slot they picked.
    promises_nudge: bool,
    /// Whether the question is a good morning too.
    is_good_morning: bool,
    /// Whether the owner can pick another slot.
    can_change: bool,
    /// Whether they are about to. Their answer stays until they pick another.
    is_changing: bool,
    /// What the owner can pick, while they are asked or are changing their answer.
    slots: Vec<MovementSlot>,
    /// The slot that the day goes by if the question gets no answer.
    unanswered_slot: Option<MovementSlot>,
    /// How the check-in was celebrated, if there is one and it is known.
    celebration: Option<Celebration>,
    problem: Option<Problem>,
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
    let celebrations = Celebrations::new(backend.celebration, is_covered);
    let has_screen = Memo::new(move |_| screen.with(Option::is_some));
    let has_icons = Memo::new(move |_| has_screen.get() && !is_covered.get());
    let mood = Memo::new(move |_| {
        let checked_in = screen.with(|screen| screen.as_ref().is_some_and(|s| s.checked_in));
        mood(sky.get(), checked_in)
    });
    let is_inviting =
        Memo::new(move |_| has_screen.get() && notifications.is_invitation_due(mood.get()));
    let situation = Memo::new(move |_| {
        // It changes with nothing but the screen and this.
        time.track();
        screen.with(|screen| Some(screen.as_ref()?.situation(&now())))
    });
    let is_changing = RwSignal::new(false);
    // Whatever comes next, be it another answer or the slot itself, ends it.
    Effect::new(move |_| {
        situation.track();
        is_changing.set(false);
    });
    // Only what the message depends on, so that it stays put when the same comes again.
    let subject = Memo::new(move |_| {
        time.track();
        let problem = problem.get();
        let situation = situation.get();
        screen.with(|screen| match screen.as_ref().zip(situation) {
            Some((screen, situation)) => {
                let now = now();
                let can_change = screen.can_change_slot(&now);
                let is_changing = can_change && is_changing.get();
                let is_asked = situation == Situation::Question;
                let slots = if is_asked || is_changing {
                    screen.slots_left(&now)
                } else {
                    Vec::new()
                };
                Subject::Today(Today {
                    habit: screen.habit,
                    day: screen.day,
                    situation,
                    promises_nudge: matches!(situation, Situation::Planned(_))
                        && screen.promises_nudge(push_trouble.get(), &now),
                    is_good_morning: screen.says_good_morning(&now),
                    can_change,
                    is_changing,
                    slots,
                    unanswered_slot: screen.unanswered_slot.filter(|_| is_asked),
                    celebration: screen.todays_celebration(),
                    problem,
                })
            }
            None if problem == Some(Problem::NoScreen(ApiError::SignedOut)) => Subject::Welcome,
            None => Subject::NoScreen(problem),
        })
    });
    let flowers = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().map(Screen::flowers).unwrap_or_default())
    });
    let note =
        Memo::new(move |_| screen.with(|screen| screen.as_ref()?.note_of_day().map(str::to_owned)));

    let pose = Memo::new(move |_| {
        let situation = match subject.get() {
            Subject::Welcome => return Pose::Waving,
            Subject::NoScreen(problem) => return waiting_pose(sky.get(), problem),
            Subject::Today(today) => today.situation,
        };
        match situation {
            Situation::Night => Pose::Sleeping,
            Situation::Started => Pose::ArmsUp,
            _ if is_inviting.get() => Pose::Waving,
            Situation::OfficeDay | Situation::Question | Situation::Skipped => Pose::Sitting,
            Situation::Planned(_)
            | Situation::SlotCame(_)
            | Situation::HomeDay
            | Situation::Unplanned => Pose::Standing,
        }
    });
    let message = move || match subject.get() {
        Subject::Welcome => view! { <Welcome /> }.into_any(),
        Subject::NoScreen(problem) => view! { <NoScreen problem busy retry /> }.into_any(),
        Subject::Today(today) => {
            let trouble = today.problem.and_then(|problem| problem.words(i18n));
            let is_alert = trouble.is_some();
            let (title, lead) = match trouble {
                Some((title, lead)) => (title.into_any(), lead.into_any()),
                None => words(i18n, &today),
            };
            view! {
                <Message title lead is_alert>
                    {actions(i18n, today, backend, is_changing)}
                </Message>
            }
            .into_any()
        }
    };

    view! {
        <main
            class="isolate mx-auto flex min-h-dvh max-w-app flex-col overflow-clip select-none"
            inert=is_covered
            on:pointerdown:capture=move |_| celebrations.touched()
            on:click:capture=move |tap| celebrations.tapped(&tap)
        >
            <Scene sky pose flowers celebration=celebrations.playing is_covered>
                <Show when=move || has_icons.get()>
                    <nav class="absolute top-[calc(env(safe-area-inset-top)+--spacing(2.5))] right-2.5 flex gap-1 text-on-sky">
                        <IconButton
                            icon=Icon::Notes
                            label=t_string!(i18n, fuel.title)
                            on_tap=move |_| pages.open(Page::Fuel)
                        />
                        <IconButton
                            icon=Icon::Settings
                            label=t_string!(i18n, settings.title)
                            on_tap=move |_| pages.open(Page::Notifications)
                        />
                    </nav>
                </Show>
                // Below the icons, and leaves room for Mavie.
                <div class="relative mx-3 mt-[calc(env(safe-area-inset-top)+--spacing(15.5))] mb-52 *:animate-rise">
                    {move || trouble.run()}
                    <Show when=move || is_inviting.get()>
                        <PushInvitationView notifications />
                    </Show>
                </div>
            </Scene>
            <Sheet>
                {message}
                {move || note.get().map(|text| view! { <Quote text /> })}
            </Sheet>
        </main>
    }
}

/// What Mavie says when nothing is wrong.
fn words(i18n: I18nContext<Locale>, today: &Today) -> (AnyView, AnyView) {
    let (title, lead) = match today.situation {
        _ if today.is_changing => (
            t_string!(i18n, question.ask_again),
            t_string!(i18n, question.lead),
        ),
        Situation::Question => {
            let title = if today.is_good_morning {
                t_string!(i18n, question.good_morning)
            } else {
                t_string!(i18n, question.ask)
            };
            let lead = match today.unanswered_slot {
                Some(slot) => t!(i18n, question.unanswered_lead, time = start(slot)).into_any(),
                None => t_string!(i18n, question.lead).into_any(),
            };
            return (title.into_any(), lead);
        }
        Situation::Planned(slot) => {
            let title = t!(i18n, question.planned, time = start(slot));
            let lead = if today.promises_nudge {
                t_string!(i18n, question.planned_nudged_lead)
            } else {
                t_string!(i18n, question.planned_lead)
            };
            return (title.into_any(), lead.into_any());
        }
        Situation::Skipped => (
            t_string!(i18n, question.skipped),
            t_string!(i18n, question.skipped_lead),
        ),
        Situation::SlotCame(_) | Situation::HomeDay | Situation::Unplanned => (
            t_string!(i18n, check_in.invite),
            t_string!(i18n, check_in.invite_lead),
        ),
        Situation::OfficeDay => (
            t_string!(i18n, days.office),
            t_string!(i18n, days.office_lead),
        ),
        Situation::Night => (
            t_string!(i18n, check_in.night),
            t_string!(i18n, check_in.night_lead),
        ),
        Situation::Started => {
            let title = match today.celebration {
                Some(Celebration::Leaves) => t_string!(i18n, check_in.celebrated.leaves),
                Some(Celebration::Dance) => t_string!(i18n, check_in.celebrated.dance),
                Some(Celebration::Fireflies) => t_string!(i18n, check_in.celebrated.fireflies),
                Some(Celebration::Birds) => t_string!(i18n, check_in.celebrated.birds),
                Some(Celebration::Somersault) => t_string!(i18n, check_in.celebrated.somersault),
                None => t_string!(i18n, check_in.done),
            };
            (title, t_string!(i18n, check_in.done_lead))
        }
    };
    (title.into_any(), lead.into_any())
}

/// What the owner can do about it, also when something is wrong.
fn actions(
    i18n: I18nContext<Locale>,
    today: Today,
    backend: Backend,
    is_changing: RwSignal<bool>,
) -> AnyView {
    let Today {
        habit,
        day,
        situation,
        slots,
        ..
    } = today;
    let busy = backend.busy;
    let begin = move || {
        view! {
            <MainAction
                label=t_string!(i18n, check_in.make)
                disabled=busy
                on_tap=move |_| backend.act(Action::CheckIn(habit))
            />
        }
    };
    let quiet = move |label, action: Action| {
        let on_tap = move |_| backend.act(action.clone());
        view! { <QuietAction label disabled=busy on_tap /> }
    };
    let start_early = move || quiet(t_string!(i18n, check_in.make_early), Action::CheckIn(habit));
    let set_today = move |label, kind| quiet(label, Action::SetDay { day, kind });
    let to_office = move || set_today(t_string!(i18n, days.to_office), DayKind::Office);
    let to_home = move || set_today(t_string!(i18n, days.to_home), DayKind::Home);
    let not_today = move || {
        let skip = Action::Answer(Answer::Skip);
        quiet(t_string!(i18n, question.not_today), skip)
    };
    let change = move || {
        let on_tap = move |_| is_changing.set(true);
        view! { <QuietAction label=t_string!(i18n, question.change) disabled=busy on_tap /> }
    };
    let choices = move || {
        let pick = move |slot| {
            if situation == Situation::Planned(slot) {
                is_changing.set(false);
            } else {
                backend.act(Action::Answer(Answer::Slot(slot)));
            }
        };
        view! {
            <Slots slots disabled=busy on_pick=pick />
            <ActionPair>{not_today()} {to_office()}</ActionPair>
        }
    };
    match situation {
        _ if today.is_changing => {
            let keep = move |_| is_changing.set(false);
            view! {
                {choices()}
                <QuietAction label=t_string!(i18n, question.keep) on_tap=keep />
            }
            .into_any()
        }
        Situation::Question => choices().into_any(),
        Situation::Started => {
            quiet(t_string!(i18n, check_in.undo), Action::UndoCheckIn(habit)).into_any()
        }
        Situation::Planned(_) => {
            view! { <ActionPair>{change()} {start_early()}</ActionPair> }.into_any()
        }
        Situation::Skipped => view! {
            <ActionPair>
                {quiet(t_string!(i18n, question.take_back), Action::TakeBackSkip)} {start_early()}
            </ActionPair>
        }
        .into_any(),
        Situation::SlotCame(_) if today.can_change => view! {
            {begin()}
            <ActionPair>{change()} {not_today()}</ActionPair>
        }
        .into_any(),
        Situation::SlotCame(_) => view! { {begin()} {not_today()} }.into_any(),
        Situation::OfficeDay => {
            view! { <ActionPair>{to_home()} {start_early()}</ActionPair> }.into_any()
        }
        Situation::HomeDay => view! { {begin()} {to_office()} }.into_any(),
        Situation::Night | Situation::Unplanned => begin().into_any(),
    }
}
