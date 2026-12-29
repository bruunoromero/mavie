//! The home: Mavie where the day has brought them, and a panel with the one thing to do.

use crate::{
    api::ApiError,
    app::Backend,
    celebrations::Celebrations,
    clock::now,
    components::{
        ActionPair, Choice, Icon, IconButton, MainAction, Message, QuietAction, ShortChoices,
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
    panel::Panel,
    places::Place,
    problem::Problem,
    proposal::ProposalCard,
    scene::Scene,
    slots::{Slots, clock_time},
    status_bar::TopEdge,
    vacation::day_in_words,
};
use jiff::{
    Zoned,
    civil::{Date, Time},
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{
    Action, Answer, Celebration, Company, DayKind, DifferentDay, Habit, InBloom, MealView, Mood,
    MovementPlace, MovementSlot, Page, PushTrouble, Screen, Situation, Sky, SlotTimes, TinyVersion,
    WayToMeals, day_of,
};

/// What the panel is about.
#[derive(Clone, PartialEq)]
enum Subject {
    Welcome,
    /// Still loading, if there is no problem.
    NoScreen(Option<Problem>),
    Today(Today),
}

/// What the owner asked the panel for, in place of what the situation says. Any other
/// situation ends it, be it by their answer or by the time, and so does a tapped push.
/// An answer that wasn't saved doesn't.
#[derive(Clone, Copy, PartialEq)]
enum Detour {
    /// To pick another slot. Their answer stays until they do.
    ChangeSlot,
    /// To say what is different today, instead of picking a slot.
    Different,
    /// To say what fits better, because they can't right now.
    CannotNow,
}

/// What the panel says and offers, now that it is known what the owner asked for.
#[derive(Clone, Copy, PartialEq)]
enum Topic {
    Now(Situation),
    /// From this situation.
    ChangeSlot(Situation),
    /// From this situation, or from changing its planned slot.
    Different(Situation),
    /// From this situation.
    CannotNow(Situation),
    /// On the page of its own, whatever the situation is.
    Meals(MealView),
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
    /// Whether Mavie will call the owner for the slot they picked.
    promises_nudge: bool,
    /// When Mavie calls again after "later", if they do.
    calls_again_at: Option<Time>,
    /// Whether the question is a good morning too.
    is_good_morning: bool,
    /// Whether Mavie is glad to have the owner back from a Vacation.
    welcomes_back: bool,
    /// Whether the slot of the first step has come.
    slot_came: bool,
    /// Whether Mavie offers to call again after "later".
    can_call_later: bool,
    /// The slot that the day goes by, with an answer or without.
    slot: Option<MovementSlot>,
    /// What the owner can still pick.
    slots: Vec<MovementSlot>,
    /// What they can change a planned one to, with the current one among them.
    slots_to_change_to: Vec<MovementSlot>,
    different_days: Vec<DifferentDay>,
    slot_times: SlotTimes,
    /// The slot that the question names, which stands if it gets no answer.
    unanswered_slot: Option<MovementSlot>,
    /// The note that a Comeback leads with.
    comeback_note: Option<String>,
    /// What Mavie suggests when it is to be something smaller.
    tiny_version: TinyVersion,
    way_leads_to: MovementPlace,
    /// What Mavie names on the way.
    company: Option<Company>,
    /// How the check-in was celebrated, if there is one.
    celebration: Option<Celebration>,
    /// The flower that it opened.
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
        let mood = mood.get();
        let is_on_vacation =
            screen.with(|screen| screen.as_ref().is_some_and(Screen::is_on_vacation));
        mood.is_some_and(|mood| notifications.is_invitation_due(mood, is_on_vacation))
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
    // Only what the message depends on, so that it stays put when the same comes again.
    let subject = Memo::new(move |_| {
        time.track();
        let problem = problem.get();
        let situation = situation.get();
        screen.with(|screen| match screen.as_ref().zip(situation) {
            Some((screen, situation)) => {
                let now = now();
                let about_meals = meals.get().filter(|_| is_about_meals.get());
                let slots_to_change_to = screen.slots_to_change_to(&now);
                let different_days = screen.different_days(&now);
                let topic = match detour.get() {
                    Some(Detour::ChangeSlot) if !slots_to_change_to.is_empty() => {
                        Topic::ChangeSlot(situation)
                    }
                    Some(Detour::Different) if !different_days.is_empty() => {
                        Topic::Different(situation)
                    }
                    Some(Detour::CannotNow) if situation.has_ways_out() => {
                        Topic::CannotNow(situation)
                    }
                    _ => Topic::Now(situation),
                };
                let topic = match about_meals {
                    Some(_) if is_changing_meals.get() => Topic::Meals(MealView::Question),
                    Some(view) => Topic::Meals(view),
                    None => topic,
                };
                let is_asked = situation == Situation::Question;
                Subject::Today(Today {
                    habit: screen.habit,
                    day: screen.day,
                    topic,
                    promises_nudge: screen.promises_nudge(push_trouble.get(), &now),
                    calls_again_at: screen.calls_again_at(push_trouble.get(), &now),
                    is_good_morning: screen.says_good_morning(&now),
                    welcomes_back: screen.welcomes_back(&now),
                    slot_came: screen.slot_came(&now),
                    can_call_later: screen.can_call_later(push_trouble.get(), &now),
                    slot: screen.slot(),
                    slots: screen.slots_left(&now),
                    slots_to_change_to,
                    different_days,
                    slot_times: screen.settings.slot_times,
                    unanswered_slot: screen.unanswered_slot.filter(|_| is_asked),
                    comeback_note: screen.comeback_note(&now).map(str::to_owned),
                    tiny_version: screen.tiny_version(),
                    way_leads_to: screen.way_leads_to(),
                    company: screen.company(&now),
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
    let flowers = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().map(Screen::flowers).unwrap_or_default())
    });
    let in_bloom = Memo::new(move |_| screen.with(|screen| screen.as_ref()?.in_bloom()));
    let place = Memo::new(move |shown: Option<&Place>| match subject.get() {
        Subject::Welcome => Place::Hill,
        // Mavie stays where they are while the screen is loaded again, but not into another day.
        Subject::NoScreen(_) => {
            let day = last_known.get().map(|(day, _)| day);
            let is_today = day == Some(day_of(&now()));
            shown.copied().filter(|_| is_today).unwrap_or_default()
        }
        Subject::Today(today) => match today.topic {
            // Whoever can't right now is still where they were.
            Topic::Now(Situation::OnTheWay) | Topic::CannotNow(Situation::OnTheWay) => {
                Place::to_move(today.way_leads_to)
            }
            Topic::Now(Situation::Tiny) => Place::to_move(today.tiny_version.place()),
            Topic::Now(Situation::Vacation(_)) => Place::Beach,
            Topic::Now(_)
            | Topic::ChangeSlot(_)
            | Topic::Different(_)
            | Topic::CannotNow(_)
            | Topic::Meals(_) => Place::Hill,
        },
    });
    let edge = expect_context::<TopEdge>();
    Effect::new(move |_| edge.place.set(place.get()));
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
        // Then they decide what to do instead.
        if matches!(topic.get(), Some(Topic::CannotNow(_))) {
            return None;
        }
        screen.with(|screen| Some(screen.as_ref()?.note_of_day(&now())?.to_owned()))
    });

    let pose = Memo::new(move |_| {
        let situation = match subject.get() {
            Subject::Welcome => return Pose::Waving,
            Subject::NoScreen(problem) => return waiting_pose(sky.get(), problem),
            Subject::Today(today) => match today.topic {
                Topic::Now(situation)
                | Topic::ChangeSlot(situation)
                | Topic::Different(situation) => situation,
                Topic::CannotNow(_) => return Pose::Sitting,
                Topic::Meals(view) => return meals::pose(view),
            },
        };
        match situation {
            Situation::Vacation(_) if mood.get() == Some(Mood::Asleep) => Pose::Sleeping,
            Situation::Night => Pose::Sleeping,
            Situation::Started => Pose::ArmsUp,
            Situation::Comeback | Situation::GetUp(_) | Situation::OnTheWay => Pose::Waving,
            Situation::Tiny => Pose::Standing,
            _ if is_inviting.get() => Pose::Waving,
            Situation::Vacation(_)
            | Situation::OfficeDay
            | Situation::Question
            | Situation::Later
            | Situation::Skipped => Pose::Sitting,
            Situation::Planned(_) | Situation::HomeDay => Pose::Standing,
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
        Subject::Welcome | Subject::NoScreen(_) => Spoken {
            words: None,
            ..before.cloned().unwrap_or_default()
        },
    });
    let message = move || match subject.get() {
        Subject::Welcome => view! { <Welcome /> }.into_any(),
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
            let actions = actions(i18n, today, backend, detour, is_changing_meals, pages);
            view! {
                <Message title quote lead is_alert>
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
            <ProposalCard proposal message=topic backend />
        </Show>
    };

    view! {
        <main
            class="isolate mx-auto flex min-h-dvh max-w-app flex-col overflow-clip"
            inert=is_covered
            on:pointerdown:capture=move |_| celebrations.touched()
            on:click:capture=move |tap| celebrations.tapped(&tap)
        >
            <Scene sky pose place flowers celebration=celebrations.playing is_covered picture>
                <Show when=move || has_icons.get()>
                    // Keeps clear of Mavie's waving arm on 375px phones while padding the chrome.
                    <nav class="absolute top-[calc(env(safe-area-inset-top)+--spacing(2.5))] right-2.5 flex gap-1.5 text-on-sky">
                        <IconButton
                            class="bg-chrome backdrop-blur-chrome"
                            icon=Icon::Notes
                            label=t_string!(i18n, fuel.title)
                            on_tap=move |_| pages.open(Page::Fuel)
                        />
                        <IconButton
                            class="bg-chrome backdrop-blur-chrome"
                            icon=Icon::Settings
                            label=t_string!(i18n, settings.title)
                            on_tap=move |_| pages.open(Page::Settings)
                        />
                    </nav>
                </Show>
                <Show when=move || place.get() == Place::Hill>
                    {move || in_bloom.get().map(|in_bloom| view! { <FlowersInWords in_bloom /> })}
                </Show>
                // Below the icons, and leaves room for Mavie.
                <div class="relative mx-3 mt-[calc(env(safe-area-inset-top)+--spacing(15.5))] mb-mavie *:animate-rise">
                    {move || trouble.run()}
                    <Show when=move || is_inviting.get()>
                        <PushInvitationView notifications />
                    </Show>
                </div>
            </Scene>
            <p role="status" class="sr-only">
                {move || spoken.get().words}
            </p>
            <Panel picture keeps_height=is_loading message=said.into_any()>
                <Show when=move || has_screen.get()>
                    <Foot backend note way_to_meals is_changing_meals pages />
                </Show>
            </Panel>
        </main>
    }
}

/// What Mavie says when nothing is wrong.
fn words(i18n: I18nContext<Locale>, today: &Today) -> (String, Option<String>) {
    let (title, lead) = words_of_topic(i18n, today);
    let Topic::Now(situation) = today.topic else {
        return (title, lead);
    };
    if !today.welcomes_back {
        return (title, lead);
    }
    // The welcome takes the place of the title, but the times below need their question.
    let lead = match lead {
        Some(lead) if situation == Situation::Question => {
            Some(format!("{} {lead}", t_string!(i18n, question.ask)))
        }
        lead => lead,
    };
    (t_string!(i18n, vacation.welcome).to_owned(), lead)
}

/// The same without a welcome.
fn words_of_topic(i18n: I18nContext<Locale>, today: &Today) -> (String, Option<String>) {
    let start = |slot| clock_time(today.slot_times.of(slot));
    let situation = match today.topic {
        Topic::Now(situation) => situation,
        Topic::ChangeSlot(_) => {
            let lead = t_string!(i18n, question.lead);
            return says(t_string!(i18n, question.ask_again), lead);
        }
        Topic::Different(_) => {
            let lead = t_string!(i18n, question.how_different_lead);
            return says(t_string!(i18n, question.how_different), lead);
        }
        Topic::CannotNow(_) => {
            let lead = t_string!(i18n, launch.what_instead);
            return says(t_string!(i18n, launch.no_problem), lead);
        }
        Topic::Meals(view) => {
            let (title, lead) = meals::words(i18n, view);
            return (title.to_owned(), lead.map(str::to_owned));
        }
    };
    let (title, lead) = match situation {
        Situation::Question => {
            let title = if today.is_good_morning {
                t_string!(i18n, question.good_morning)
            } else {
                t_string!(i18n, question.ask)
            };
            return match today.unanswered_slot {
                Some(slot) => says(
                    title,
                    t_string!(i18n, question.unanswered_lead, time = start(slot)),
                ),
                None => says(title, t_string!(i18n, question.lead)),
            };
        }
        Situation::Planned(slot) => {
            let lead = if today.promises_nudge {
                t_string!(i18n, question.planned_nudged_lead)
            } else {
                t_string!(i18n, question.planned_lead)
            };
            return says(t_string!(i18n, question.planned, time = start(slot)), lead);
        }
        Situation::Comeback => {
            let enough = t_string!(i18n, tiny.enough);
            let mut lead = format!("{enough} {}", tiny_words(i18n, today.tiny_version));
            if today.comeback_note.is_some() {
                lead = format!("{} {lead}", t_string!(i18n, comeback.written));
            }
            return says(t_string!(i18n, comeback.title), lead);
        }
        Situation::GetUp(_) => {
            let title = if today.slot_came {
                t_string!(i18n, launch.time)
            } else {
                t_string!(i18n, launch.almost_time)
            };
            (title, t_string!(i18n, launch.get_up))
        }
        Situation::OnTheWay => {
            let company = today.company.map(|it| company_words(i18n, it).to_owned());
            return (t_string!(i18n, launch.on_the_way).to_owned(), company);
        }
        Situation::Tiny => (
            t_string!(i18n, tiny.enough),
            tiny_words(i18n, today.tiny_version),
        ),
        Situation::Later => {
            let title = t_string!(i18n, launch.agreed);
            return match today.calls_again_at {
                Some(at) => says(
                    title,
                    t_string!(i18n, launch.calls_again, time = clock_time(at)),
                ),
                None => says(title, t_string!(i18n, launch.tell_me)),
            };
        }
        Situation::Skipped => (
            t_string!(i18n, question.skipped),
            t_string!(i18n, question.skipped_lead),
        ),
        Situation::HomeDay => (
            t_string!(i18n, check_in.invite),
            t_string!(i18n, check_in.invite_lead),
        ),
        Situation::Vacation(back) => {
            let day = day_in_words(i18n, back);
            return says(
                t_string!(i18n, vacation.title),
                t_string!(i18n, vacation.lead, day),
            );
        }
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
            return says(title, lead);
        }
    };
    says(title, lead)
}

fn says(title: impl Into<String>, lead: impl Into<String>) -> (String, Option<String>) {
    (title.into(), Some(lead.into()))
}

fn tiny_words(i18n: I18nContext<Locale>, tiny: TinyVersion) -> &'static str {
    match tiny {
        TinyVersion::EpisodeOrAtHome => t_string!(i18n, tiny.episode_or_at_home),
        TinyVersion::EpisodeOrOutside => t_string!(i18n, tiny.episode_or_outside),
        TinyVersion::TreadmillEpisode => t_string!(i18n, tiny.treadmill_episode),
        TinyVersion::AtHomeOrOutside => t_string!(i18n, tiny.at_home_or_outside),
        TinyVersion::AtHome => t_string!(i18n, tiny.at_home),
        TinyVersion::Outdoors => t_string!(i18n, tiny.outdoors),
        TinyVersion::AtGym => t_string!(i18n, tiny.at_gym),
    }
}

fn company_words(i18n: I18nContext<Locale>, company: Company) -> &'static str {
    match company {
        Company::CheerfulMusic => t_string!(i18n, company.cheerful_music),
        Company::Podcast => t_string!(i18n, company.podcast),
        Company::OldMusic => t_string!(i18n, company.old_music),
        Company::Episode => t_string!(i18n, company.episode),
        Company::Audiobook => t_string!(i18n, company.audiobook),
        Company::FunnyPodcast => t_string!(i18n, company.funny_podcast),
    }
}

/// What the owner can do about it, also when something is wrong.
fn actions(
    i18n: I18nContext<Locale>,
    today: Today,
    backend: Backend,
    detour: RwSignal<Option<Detour>>,
    is_changing_meals: RwSignal<bool>,
    pages: Pages,
) -> AnyView {
    let Today {
        habit,
        day,
        topic,
        can_call_later,
        slot,
        slots,
        slots_to_change_to,
        different_days,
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
    let can_change_slot = !slots_to_change_to.is_empty();
    let start_early = move || quiet(t_string!(i18n, check_in.make_early), Action::CheckIn(habit));
    let set_today = move |label, kind| quiet(label, Action::SetDay { day, kind });
    let to_office = move || set_today(t_string!(i18n, days.to_office), DayKind::Office);
    let set_off = move |label| quiet(label, Action::SetOff);
    let to_home = move || set_today(t_string!(i18n, days.to_home), DayKind::Home);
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
    let different = move || {
        let on_tap = move |_| detour.set(Some(Detour::Different));
        view! { <QuietAction label=t_string!(i18n, question.different) disabled=busy on_tap /> }
    };
    // Picking the current one only leads back.
    let choices = move |slots, current: Option<MovementSlot>| {
        let pick = move |picked| {
            if current == Some(picked) {
                detour.set(None);
            } else {
                backend.act(Action::Answer(Answer::Slot(picked)));
            }
        };
        view! { <Slots slots times=slot_times current disabled=busy on_pick=pick /> }
    };
    let short = move |label: &'static str, detail: Option<&'static str>, action: Action| {
        let on_tap = move |_| backend.act(action.clone());
        view! { <Choice is_short=true label detail disabled=busy on_tap /> }
    };
    let differ = move |days: Vec<DifferentDay>| {
        let answer = move |different| {
            let (label, action) = match different {
                DifferentDay::NotToday => (
                    t_string!(i18n, question.not_today),
                    Action::Answer(Answer::Skip),
                ),
                DifferentDay::AtOffice => {
                    let kind = DayKind::Office;
                    (
                        t_string!(i18n, question.at_office),
                        Action::SetDay { day, kind },
                    )
                }
                DifferentDay::AlreadyStarted => {
                    (t_string!(i18n, check_in.make_early), Action::CheckIn(habit))
                }
            };
            short(label, None, action)
        };
        // Whoever has a plan came from changing its slot.
        let back = can_change_slot.then_some(Detour::ChangeSlot);
        view! {
            <ShortChoices>{days.into_iter().map(answer).collect_view()}</ShortChoices>
            <QuietAction label=t_string!(i18n, question.back) on_tap=move |_| detour.set(back) />
        }
    };
    let ways_out = move || {
        let later = if can_call_later {
            t_string!(i18n, launch.later_called_detail)
        } else {
            t_string!(i18n, launch.later_detail)
        };
        let later = short(t_string!(i18n, launch.later), Some(later), Action::Later);
        let detail = t_string!(i18n, launch.not_today_detail);
        let skip = Action::Answer(Answer::Skip);
        let not_today = short(t_string!(i18n, question.not_today), Some(detail), skip);
        let detail = t_string!(i18n, launch.smaller_detail);
        let smaller = short(
            t_string!(i18n, launch.smaller),
            Some(detail),
            Action::Shrink,
        );
        view! {
            <ShortChoices>
                {later} {smaller} {not_today}
            </ShortChoices>
            {go_back(t_string!(i18n, launch.back))}
        }
    };
    let situation = match topic {
        Topic::Now(situation) => situation,
        Topic::ChangeSlot(_) => {
            // Only one of them. Where the first is offered, the current slot leads back.
            let quiet = if different_days.is_empty() {
                go_back(t_string!(i18n, question.keep)).into_any()
            } else {
                different().into_any()
            };
            return view! { {choices(slots_to_change_to, slot)} {quiet} }.into_any();
        }
        Topic::Different(_) => return differ(different_days).into_any(),
        Topic::CannotNow(_) => return ways_out().into_any(),
        Topic::Meals(view) => {
            let is_changing = is_changing_meals;
            return view! { <MealAnswers view backend is_changing pages /> }.into_any();
        }
    };
    match situation {
        Situation::Question => view! { {choices(slots, None)} {different()} }.into_any(),
        Situation::Comeback => view! { {begin()} {different()} }.into_any(),
        Situation::Started => {
            quiet(t_string!(i18n, check_in.undo), Action::UndoCheckIn(habit)).into_any()
        }
        Situation::Planned(_) => {
            let set_off = set_off(t_string!(i18n, launch.set_off_early));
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
        Situation::Tiny => {
            let back = quiet(t_string!(i18n, launch.back), Action::TakeBackShrink);
            view! { {begin()} {back} }.into_any()
        }
        Situation::Later => {
            let set_off = set_off(t_string!(i18n, launch.can_go));
            if can_change_slot {
                view! { <ActionPair>{change()} {set_off}</ActionPair> }.into_any()
            } else {
                set_off.into_any()
            }
        }
        Situation::Skipped => {
            let take_back = quiet(t_string!(i18n, question.take_back), Action::TakeBackSkip);
            view! { <ActionPair>{take_back} {start_early()}</ActionPair> }.into_any()
        }
        Situation::Vacation(_) => {
            let end = quiet(t_string!(i18n, vacation.end), Action::EndVacation);
            view! { <ActionPair>{end} {start_early()}</ActionPair> }.into_any()
        }
        Situation::OfficeDay => {
            view! { <ActionPair>{to_home()} {start_early()}</ActionPair> }.into_any()
        }
        Situation::HomeDay => view! { {begin()} {to_office()} }.into_any(),
        Situation::Night => begin().into_any(),
    }
}
