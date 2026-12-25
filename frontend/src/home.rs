//! The home: Mavie where the day has brought them, and a sheet with the one thing to do.

use crate::{
    anime,
    api::ApiError,
    app::Backend,
    boredom::{self, BoredomAnswers, BoredomResponse},
    celebrations::Celebrations,
    clock::now,
    components::{
        ActionPair, Choice, ChoiceList, Icon, IconButton, MainAction, Message, QuietAction, Sheet,
    },
    flowers::{FlowersInWords, opened_in_words},
    foot::Foot,
    i18n::*,
    meals::{self, MealAnswers},
    motion::Pose,
    no_screen::{NoScreen, Welcome, waiting_pose},
    notifications::Notifications,
    notifications_view::PushInvitationView,
    pages::Pages,
    places::Place,
    problem::Problem,
    proposal::ProposalCard,
    scene::Scene,
    slots::{Slots, clock_time},
    theme,
    tiny_versions::{TinyVersions, episode},
};
use jiff::{
    Zoned,
    civil::{Date, Time},
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Anime, Answer, Celebration, DayKind, Habit, InBloom, MealView, MovementSlot, Page,
    Proposal, PushTrouble, Screen, Situation, Sky, SlotTimes, Theme, TinyVersion, WayToMeals,
    day_of,
};

/// What the sheet is about.
#[derive(Clone, PartialEq)]
enum Subject {
    Welcome,
    /// Still loading, if there is no problem.
    NoScreen(Option<Problem>),
    Today(Today),
}

/// What the owner asked the sheet for, in place of what the situation says. Any other
/// situation ends it, be it by their answer or by the time, and so does a tapped push.
/// An answer that wasn't saved doesn't.
#[derive(Clone, Copy, PartialEq)]
enum Detour {
    /// To pick another slot. Their answer stays until they do.
    ChangeSlot,
    /// To say why they can't right now.
    CannotNow,
    /// To choose something smaller.
    Shrink,
    /// To choose a Theme, because the activity got boring.
    PickTheme,
}

/// What the sheet says and offers, now that it is known what the owner asked for.
#[derive(Clone, Copy, PartialEq)]
enum Topic {
    Now(Situation),
    /// From this situation.
    ChangeSlot(Situation),
    CannotNow,
    /// From this situation, which can be a Tiny Version already.
    Shrink(Situation),
    /// What got boring, whatever the situation is.
    Boredom,
    PickTheme,
    /// On the page of its own, whatever the situation is.
    Meals(MealView),
}

/// What the home has to say and offer today.
#[derive(Clone, PartialEq)]
struct Today {
    habit: Habit,
    day: Date,
    topic: Topic,
    /// Whether Mavie will call the owner for the slot they picked.
    promises_nudge: bool,
    /// When Mavie calls after the meeting, if they do.
    back_from_meeting: Option<Time>,
    /// Whether the question is a good morning too.
    is_good_morning: bool,
    /// Whether the slot of the first step has come.
    slot_came: bool,
    /// Whether Mavie offers to call after a meeting.
    can_call_after_meeting: bool,
    /// The slot that the day goes by, with an answer or without.
    slot: Option<MovementSlot>,
    can_change_slot: bool,
    /// What the owner can still pick.
    slots: Vec<MovementSlot>,
    slot_times: SlotTimes,
    /// The slot that the question names, which stands if it gets no answer.
    unanswered_slot: Option<MovementSlot>,
    /// The note that a Comeback leads with.
    comeback_note: Option<String>,
    /// The Theme that goes along with what there is to do now.
    theme: Option<Theme>,
    /// How the check-in was celebrated, if there is one and it is known.
    celebration: Option<Celebration>,
    /// The flower that it opened, if that is known.
    opened: Option<InBloom>,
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
    let is_about_meals = Memo::new(move |_| pages.current() == Page::Meals);
    let is_elsewhere = Memo::new(move |_| is_covered.get() || is_about_meals.get());
    let celebrations = Celebrations::new(backend.celebration, is_elsewhere);
    let has_screen = Memo::new(move |_| screen.with(Option::is_some));
    let has_icons = Memo::new(move |_| has_screen.get() && !is_covered.get());
    let mood = Memo::new(move |_| {
        time.track();
        screen.with(|screen| Some(screen.as_ref()?.mood(&now())))
    });
    let is_inviting = Memo::new(move |_| {
        mood.get()
            .is_some_and(|mood| notifications.is_invitation_due(mood))
    });
    let situation = Memo::new(move |_| {
        // It changes with nothing but the screen and this.
        time.track();
        screen.with(|screen| Some(screen.as_ref()?.situation(&now())))
    });
    let detour = RwSignal::new(None);
    // While the screen is loaded again, what it said before still counts.
    let last_known = Memo::new(move |before: Option<&Option<(Date, Situation)>>| {
        let day = screen.with(|screen| Some(screen.as_ref()?.day));
        day.zip(situation.get()).or(before.copied().flatten())
    });
    Effect::new(move |_| {
        last_known.track();
        pages.tapped.track();
        detour.set(None);
    });
    let meals = Memo::new(move |_| {
        time.track();
        screen.with(|screen| screen.as_ref()?.meals(&now()))
    });
    Effect::new(move |_| {
        if is_about_meals.get() && has_screen.get() && meals.get().is_none() {
            pages.replace(Page::Home);
        }
    });
    let is_changing_meals = meals::changing(backend, pages);
    let said_to_boredom = RwSignal::new(None);
    // Only what the message depends on, so that it stays put when the same comes again.
    let subject = Memo::new(move |_| {
        time.track();
        let problem = problem.get();
        let situation = situation.get();
        screen.with(|screen| match screen.as_ref().zip(situation) {
            Some((screen, situation)) => {
                let now = now();
                let about_meals = meals.get().filter(|_| is_about_meals.get());
                let is_boring = screen.proposal(&now) == Some(Proposal::BoredomQuestion);
                let topic = match detour.get() {
                    Some(Detour::ChangeSlot) if screen.can_change_slot(&now) => {
                        Topic::ChangeSlot(situation)
                    }
                    Some(Detour::CannotNow) if situation.is_launch_sequence() => Topic::CannotNow,
                    Some(Detour::Shrink) if situation.is_launch_sequence() => {
                        Topic::Shrink(situation)
                    }
                    Some(Detour::PickTheme) if is_boring => Topic::PickTheme,
                    _ if is_boring => Topic::Boredom,
                    _ => Topic::Now(situation),
                };
                let topic = match about_meals {
                    Some(_) if is_changing_meals.get() => Topic::Meals(MealView::Question),
                    Some(view) => Topic::Meals(view),
                    None => topic,
                };
                let is_detour = !matches!(topic, Topic::Now(_));
                let is_asked = situation == Situation::Question;
                Subject::Today(Today {
                    habit: screen.habit,
                    day: screen.day,
                    topic,
                    promises_nudge: screen.promises_nudge(push_trouble.get(), &now),
                    back_from_meeting: screen.back_from_meeting(push_trouble.get(), &now),
                    is_good_morning: screen.says_good_morning(&now),
                    slot_came: screen.slot_came(&now),
                    can_call_after_meeting: screen.can_call_after_meeting(push_trouble.get(), &now),
                    slot: screen.slot(),
                    can_change_slot: screen.can_change_slot(&now),
                    slots: screen.slots_left(&now),
                    slot_times: screen.settings.slot_times,
                    unanswered_slot: screen.unanswered_slot.filter(|_| is_asked),
                    comeback_note: screen.comeback_note(&now).map(str::to_owned),
                    theme: screen.theme_to_go_with(&now).filter(|_| !is_detour),
                    celebration: screen.todays_celebration(),
                    opened: screen.opened_today(),
                    problem,
                })
            }
            None if problem == Some(Problem::NoScreen(ApiError::SignedOut)) => Subject::Welcome,
            None => Subject::NoScreen(problem),
        })
    });
    let topic = Memo::new(move |_| match subject.get() {
        Subject::Today(today) => Some(today.topic),
        Subject::Welcome | Subject::NoScreen(_) => None,
    });
    let proposal = Memo::new(move |_| {
        time.track();
        // Anything else the owner asked for comes first.
        if !matches!(topic.get(), Some(Topic::Now(_))) {
            return None;
        }
        screen.with(|screen| screen.as_ref()?.proposal(&now()))
    });
    let said_now = Memo::new(move |_| {
        let topic = topic.get();
        topic.filter(|topic| !matches!(topic, Topic::Boredom | Topic::PickTheme))
    });
    let flowers = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().map(Screen::flowers).unwrap_or_default())
    });
    let in_bloom = Memo::new(move |_| screen.with(|screen| Some(screen.as_ref()?.in_bloom())));
    let place = Memo::new(move |shown: Option<&Place>| match subject.get() {
        Subject::Welcome => Place::Hill,
        // Mavie stays where they are while the screen is loaded again, but not into another day.
        Subject::NoScreen(_) => {
            let day = last_known.get().map(|(day, _)| day);
            let is_today = day == Some(day_of(&now()));
            shown.copied().filter(|_| is_today).unwrap_or_default()
        }
        Subject::Today(today) => match today.topic {
            Topic::CannotNow => Place::Room,
            Topic::ChangeSlot(from) if from.is_launch_sequence() => Place::Room,
            Topic::Shrink(_)
            | Topic::Now(Situation::OnTheWay | Situation::Tiny(TinyVersion::TreadmillEpisode)) => {
                Place::Gym
            }
            Topic::Now(Situation::Tiny(TinyVersion::AtHome)) => Place::Mat,
            Topic::ChangeSlot(_)
            | Topic::Now(_)
            | Topic::Boredom
            | Topic::PickTheme
            | Topic::Meals(_) => Place::Hill,
        },
    });
    let way_to_meals = Memo::new(move |_| {
        time.track();
        if is_about_meals.get() {
            return None;
        }
        screen.with(|screen| screen.as_ref()?.way_to_meals(&now()))
    });
    let note = Memo::new(move |_| {
        time.track();
        if way_to_meals.get().is_some_and(WayToMeals::replaces_note) {
            return None;
        }
        // Anywhere else they decide what to do instead, or have one thing to do.
        if place.get() != Place::Hill {
            return None;
        }
        screen.with(|screen| Some(screen.as_ref()?.note_of_day(&now())?.to_owned()))
    });

    let pose = Memo::new(move |_| {
        let situation = match subject.get() {
            Subject::Welcome => return Pose::Waving,
            Subject::NoScreen(problem) => return waiting_pose(sky.get(), problem),
            Subject::Today(_) if place.get() == Place::Room => return Pose::Sitting,
            Subject::Today(today) => match today.topic {
                Topic::Now(situation) | Topic::ChangeSlot(situation) => situation,
                Topic::CannotNow | Topic::Boredom | Topic::PickTheme => return Pose::Sitting,
                Topic::Shrink(_) => return Pose::Standing,
                Topic::Meals(view) => return meals::pose(view),
            },
        };
        match situation {
            Situation::Night | Situation::Resting => Pose::Sleeping,
            Situation::Started => Pose::ArmsUp,
            Situation::Comeback | Situation::GetUp(_) | Situation::OnTheWay => Pose::Waving,
            Situation::Tiny(_) => Pose::Standing,
            _ if is_inviting.get() => Pose::Waving,
            Situation::OfficeDay
            | Situation::Question
            | Situation::InMeeting
            | Situation::Skipped => Pose::Sitting,
            Situation::Planned(_) | Situation::HomeDay | Situation::Unplanned => Pose::Standing,
        }
    });
    // The answers go away under the finger, so VoiceOver must say what comes in their place.
    let spoken = Memo::new(move |_| match subject.get() {
        Subject::Today(Today {
            topic: Topic::Meals(view),
            problem: None,
            ..
        }) => Some(meals::words(i18n, view).0),
        Subject::Today(Today {
            topic: Topic::PickTheme,
            problem: None,
            ..
        }) => Some(boredom::words(i18n, true).0),
        _ => None,
    });
    // Apart from the subject, so that the next episode only changes its own words.
    let anime = Memo::new(move |_| anime::known(screen));
    let message = move || match subject.get() {
        Subject::Welcome => view! { <Welcome /> }.into_any(),
        Subject::NoScreen(problem) => view! { <NoScreen problem busy retry /> }.into_any(),
        Subject::Today(today) => {
            let trouble = today.problem.and_then(|problem| problem.words(i18n));
            let is_alert = trouble.is_some();
            let (title, lead) = match trouble {
                Some((title, lead)) => (title.into_any(), Some(lead.into_any())),
                None => words(i18n, &today, anime),
            };
            // What went wrong takes the place of all that Mavie says.
            let theme = today.theme.filter(|_| !is_alert);
            let theme = theme.map(|theme| theme::words(i18n, theme).on_the_way);
            let quote = today.comeback_note.clone().filter(|_| !is_alert);
            let is_picking = today.topic == Topic::PickTheme;
            let actions = if is_picking || today.topic == Topic::Boredom {
                let pick = move |picks: bool| detour.set(picks.then_some(Detour::PickTheme));
                let pick = Callback::new(pick);
                let said = said_to_boredom;
                view! { <BoredomAnswers is_picking pick said backend pages /> }.into_any()
            } else {
                actions(
                    i18n,
                    today,
                    anime,
                    backend,
                    detour,
                    is_changing_meals,
                    pages,
                )
            };
            view! {
                <Message title quote lead is_alert>
                    {theme.map(|words| view! { <p class="font-medium text-pretty">{words}</p> })}
                    {actions}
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
            <Scene sky pose place flowers celebration=celebrations.playing is_covered>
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
                <Show when=move || place.get() == Place::Hill>
                    {move || in_bloom.get().map(|in_bloom| view! { <FlowersInWords in_bloom /> })}
                </Show>
                // Below the icons, and leaves room for Mavie.
                <div class="relative mx-3 mt-[calc(env(safe-area-inset-top)+--spacing(15.5))] mb-52 *:animate-rise">
                    {move || trouble.run()}
                    <Show when=move || is_inviting.get()>
                        <PushInvitationView notifications />
                    </Show>
                </div>
            </Scene>
            <p role="status" class="sr-only">
                {spoken}
            </p>
            <Sheet>
                {message}
                <Show when=move || has_screen.get()>
                    <BoredomResponse said=said_to_boredom message=said_now />
                    <ProposalCard proposal message=topic backend />
                    <Foot backend note way_to_meals is_changing_meals pages />
                </Show>
            </Sheet>
        </main>
    }
}

/// What Mavie says when nothing is wrong.
fn words(
    i18n: I18nContext<Locale>,
    today: &Today,
    anime: Memo<Option<Anime>>,
) -> (AnyView, Option<AnyView>) {
    let situation = match today.topic {
        Topic::Now(situation) => situation,
        Topic::ChangeSlot(_) => {
            let lead = t_string!(i18n, question.lead).into_any();
            return (t_string!(i18n, question.ask_again).into_any(), Some(lead));
        }
        Topic::CannotNow => {
            return (t_string!(i18n, launch.what_happened).into_any(), None);
        }
        Topic::Meals(view) => {
            let (title, lead) = meals::words(i18n, view);
            return (title.into_any(), lead.map(IntoAny::into_any));
        }
        Topic::Boredom | Topic::PickTheme => {
            let (title, lead) = boredom::words(i18n, today.topic == Topic::PickTheme);
            return (title.into_any(), Some(lead.into_any()));
        }
        Topic::Shrink(_) => {
            let lead = t_string!(i18n, tiny.offer_lead).into_any();
            return (t_string!(i18n, tiny.offer).into_any(), Some(lead));
        }
    };
    let start = |slot| clock_time(today.slot_times.of(slot));
    let (title, lead) = match situation {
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
            return (title.into_any(), Some(lead));
        }
        Situation::Planned(slot) => {
            let title = t!(i18n, question.planned, time = start(slot));
            let lead = if today.promises_nudge {
                t_string!(i18n, question.planned_nudged_lead)
            } else {
                t_string!(i18n, question.planned_lead)
            };
            return (title.into_any(), Some(lead.into_any()));
        }
        Situation::Comeback => {
            let lead = if today.comeback_note.is_some() {
                t_string!(i18n, comeback.written)
            } else {
                t_string!(i18n, comeback.without_note)
            };
            (t_string!(i18n, comeback.title), lead)
        }
        Situation::GetUp(_) => {
            let title = if today.slot_came {
                t_string!(i18n, launch.time)
            } else {
                t_string!(i18n, launch.almost_time)
            };
            (title, t_string!(i18n, launch.get_up))
        }
        Situation::OnTheWay => (
            t_string!(i18n, launch.on_the_way),
            t_string!(i18n, launch.on_the_way_lead),
        ),
        Situation::Tiny(TinyVersion::TreadmillEpisode) => {
            // Said again when it changes, because the owner stays here.
            let unknown = t_string!(i18n, tiny.episode_step);
            let title = view! { <span aria-live="polite">{episode(i18n, anime, unknown)}</span> };
            let lead = t_string!(i18n, tiny.episode_step_lead).into_any();
            return (title.into_any(), Some(lead));
        }
        Situation::Tiny(TinyVersion::AtHome) => (
            t_string!(i18n, tiny.at_home_step),
            t_string!(i18n, tiny.at_home_step_lead),
        ),
        Situation::InMeeting => {
            let lead = match today.back_from_meeting {
                Some(back) => t!(i18n, launch.meeting_back, time = clock_time(back)).into_any(),
                None => t_string!(i18n, launch.meeting_lead).into_any(),
            };
            return (t_string!(i18n, launch.meeting).into_any(), Some(lead));
        }
        Situation::Skipped => (
            t_string!(i18n, question.skipped),
            t_string!(i18n, question.skipped_lead),
        ),
        Situation::Resting => (
            t_string!(i18n, launch.resting),
            t_string!(i18n, launch.resting_lead),
        ),
        Situation::HomeDay | Situation::Unplanned => (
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
            let lead = match today.opened {
                Some(in_bloom) => opened_in_words(i18n, in_bloom),
                None => t_string!(i18n, check_in.done_lead).to_owned(),
            };
            return (title.into_any(), Some(lead.into_any()));
        }
    };
    (title.into_any(), Some(lead.into_any()))
}

/// What the owner can do about it, also when something is wrong.
fn actions(
    i18n: I18nContext<Locale>,
    today: Today,
    anime: Memo<Option<Anime>>,
    backend: Backend,
    detour: RwSignal<Option<Detour>>,
    is_changing_meals: RwSignal<bool>,
    pages: Pages,
) -> AnyView {
    let Today {
        habit,
        day,
        topic,
        can_call_after_meeting,
        slot,
        can_change_slot,
        slots,
        slot_times,
        ..
    } = today;
    let busy = backend.busy;
    let main = move |label: &'static str, action: Action| {
        let on_tap = move |_| backend.act(action.clone());
        view! { <MainAction label disabled=busy on_tap /> }
    };
    let begin = move || main(t_string!(i18n, check_in.make), Action::CheckIn(habit));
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
        let on_tap = move |_| detour.set(Some(Detour::ChangeSlot));
        view! { <QuietAction label=t_string!(i18n, question.change) disabled=busy on_tap /> }
    };
    let cannot_now = move || {
        let on_tap = move |_| detour.set(Some(Detour::CannotNow));
        view! { <QuietAction label=t_string!(i18n, launch.cannot_now) disabled=busy on_tap /> }
    };
    let go_back = move |label| {
        view! { <QuietAction label on_tap=move |_| detour.set(None) /> }
    };
    let choices = move || {
        let is_changing = matches!(topic, Topic::ChangeSlot(_));
        let pick = move |picked| {
            if is_changing && slot == Some(picked) {
                detour.set(None);
            } else {
                backend.act(Action::Answer(Answer::Slot(picked)));
            }
        };
        view! {
            <Slots slots times=slot_times disabled=busy on_pick=pick />
            <ActionPair>{not_today()} {to_office()}</ActionPair>
        }
    };
    let ways_out = move || {
        let after_meeting = if can_call_after_meeting {
            t_string!(i18n, launch.in_meeting_called_detail)
        } else {
            t_string!(i18n, launch.in_meeting_detail)
        };
        let back = go_back(t_string!(i18n, launch.back));
        let back = if can_change_slot {
            view! { <ActionPair>{back} {change()}</ActionPair> }.into_any()
        } else {
            back.into_any()
        };
        view! {
            <ChoiceList>
                <Choice
                    label=t_string!(i18n, launch.in_meeting)
                    detail=after_meeting
                    disabled=busy
                    on_tap=move |_| backend.act(Action::InMeeting)
                />
                <Choice
                    label=t_string!(i18n, launch.smaller)
                    detail=t_string!(i18n, launch.smaller_detail)
                    disabled=busy
                    on_tap=move |_| detour.set(Some(Detour::Shrink))
                />
                <Choice
                    label=t_string!(i18n, launch.rest)
                    detail=t_string!(i18n, launch.rest_detail)
                    disabled=busy
                    on_tap=move |_| backend.act(Action::Rest)
                />
            </ChoiceList>
            {back}
        }
    };
    let shrink = move |from| {
        let pick = move |picked| {
            if from == Situation::Tiny(picked) {
                detour.set(None);
            } else {
                backend.act(Action::ShrinkTo(picked));
            }
        };
        view! {
            <TinyVersions anime disabled=busy on_pick=pick />
            {go_back(t_string!(i18n, launch.back))}
        }
    };
    let which_episode = move || {
        let has_anime = Memo::new(move |_| anime.with(Option::is_some));
        let next = move |_| {
            if let Some(anime) = anime.get_untracked() {
                backend.act(Action::SetAnime(anime.at_next_episode()));
            }
        };
        let choose = move |label| {
            view! { <QuietAction label on_tap=move |_| pages.open(Page::Anime) /> }
        };
        // The owner may tap for several. A button that is really disabled would lose the focus.
        let is_waiting = move || busy.get().to_string();
        move || {
            if has_anime.get() {
                view! {
                    <ActionPair>
                        <QuietAction
                            attr:aria-disabled=is_waiting
                            label=t_string!(i18n, anime.next)
                            on_tap=next
                        />
                        {choose(t_string!(i18n, anime.change))}
                    </ActionPair>
                }
                .into_any()
            } else {
                choose(t_string!(i18n, anime.choose)).into_any()
            }
        }
    };
    let situation = match topic {
        Topic::Now(situation) => situation,
        Topic::ChangeSlot(_) => {
            return view! { {choices()} {go_back(t_string!(i18n, question.keep))} }.into_any();
        }
        Topic::CannotNow => return ways_out().into_any(),
        Topic::Shrink(from) => return shrink(from).into_any(),
        // They have answers of their own.
        Topic::Boredom | Topic::PickTheme => return ().into_any(),
        Topic::Meals(view) => {
            let is_changing = is_changing_meals;
            return view! { <MealAnswers view backend is_changing pages /> }.into_any();
        }
    };
    match situation {
        Situation::Question => view! { {choices()} {start_early()} }.into_any(),
        Situation::Comeback => {
            let pick = move |picked| backend.act(Action::ShrinkTo(picked));
            view! {
                <TinyVersions anime disabled=busy on_pick=pick />
                <ActionPair>{not_today()} {to_office()}</ActionPair>
            }
            .into_any()
        }
        Situation::Started => {
            quiet(t_string!(i18n, check_in.undo), Action::UndoCheckIn(habit)).into_any()
        }
        Situation::Planned(_) => {
            let set_off = quiet(t_string!(i18n, launch.set_off_early), Action::SetOff);
            view! { <ActionPair>{change()} {set_off}</ActionPair> }.into_any()
        }
        Situation::GetUp(_) => {
            view! { {main(t_string!(i18n, launch.set_off), Action::SetOff)} {cannot_now()} }
                .into_any()
        }
        Situation::OnTheWay => {
            let arrive = main(t_string!(i18n, launch.arrived), Action::CheckIn(habit));
            view! { {arrive} {cannot_now()} }.into_any()
        }
        Situation::Tiny(tiny) => {
            let which = (tiny == TinyVersion::TreadmillEpisode).then(which_episode);
            view! { {begin()} {which} {cannot_now()} }.into_any()
        }
        Situation::InMeeting => {
            let is_over = quiet(t_string!(i18n, launch.meeting_over), Action::EndMeeting);
            view! { <ActionPair>{is_over} {start_early()}</ActionPair> }.into_any()
        }
        Situation::Skipped => view! {
            <ActionPair>
                {quiet(t_string!(i18n, question.take_back), Action::TakeBackSkip)} {start_early()}
            </ActionPair>
        }
        .into_any(),
        Situation::Resting => {
            quiet(t_string!(i18n, launch.resting_undo), Action::TakeBackSkip).into_any()
        }
        Situation::OfficeDay => {
            view! { <ActionPair>{to_home()} {start_early()}</ActionPair> }.into_any()
        }
        Situation::HomeDay => view! { {begin()} {to_office()} }.into_any(),
        Situation::Night | Situation::Unplanned => begin().into_any(),
    }
}
