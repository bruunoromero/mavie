//! The home: Mavie on the hill, and a sheet with the one thing to do.

use crate::{
    api::ApiError,
    app::Backend,
    celebrations::Celebrations,
    components::{Icon, IconButton, MainAction, Message, QuietAction, Quote, Sheet},
    i18n::*,
    motion::Pose,
    no_screen::{NoScreen, Welcome, waiting_pose},
    notifications::Notifications,
    notifications_view::PushInvitationView,
    pages::Pages,
    problem::Problem,
    scene::Scene,
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, Celebration, Habit, Mood, Page, Screen, Sky, mood};

/// What the sheet is about.
#[derive(Clone, Copy, PartialEq)]
enum Subject {
    Welcome,
    /// Still loading, if there is no problem.
    NoScreen(Option<Problem>),
    Today {
        habit: Habit,
        mood: Mood,
        /// How the check-in was celebrated, if there is one and it is known.
        celebration: Option<Celebration>,
        problem: Option<Problem>,
    },
}

/// It stays below an open page, out of reach.
///
/// `trouble` is the warning that every page shows when pushes stopped.
#[component]
pub fn Home(
    #[prop(into)] sky: Signal<Sky>,
    backend: Backend,
    notifications: Notifications,
    pages: Pages,
    is_covered: Memo<bool>,
    #[prop(into)] trouble: ViewFn,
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
    // Only what the message depends on, so that it stays put when the same comes again.
    let subject = Memo::new(move |_| {
        let problem = problem.get();
        screen.with(|screen| match screen {
            Some(screen) => Subject::Today {
                habit: screen.habit,
                mood: mood.get(),
                celebration: screen.todays_celebration(),
                problem,
            },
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
        let mood = match subject.get() {
            Subject::Welcome => return Pose::Waving,
            Subject::NoScreen(problem) => return waiting_pose(sky.get(), problem),
            Subject::Today { mood, .. } => mood,
        };
        match mood {
            Mood::Asleep => Pose::Sleeping,
            Mood::Happy => Pose::ArmsUp,
            Mood::Ready if is_inviting.get() => Pose::Waving,
            Mood::Ready => Pose::Standing,
        }
    });
    let message = move || match subject.get() {
        Subject::Welcome => view! { <Welcome /> }.into_any(),
        Subject::NoScreen(problem) => view! { <NoScreen problem busy retry /> }.into_any(),
        Subject::Today {
            habit,
            mood,
            celebration,
            problem,
        } => {
            let trouble = problem.and_then(|problem| problem.words(i18n));
            let is_alert = trouble.is_some();
            let (title, lead) = trouble.unwrap_or_else(|| words(i18n, mood, celebration));
            let action = if mood == Mood::Happy {
                view! {
                    <QuietAction
                        label=t_string!(i18n, check_in.undo)
                        disabled=busy
                        on_tap=move |_| backend.act(Action::UndoCheckIn(habit))
                    />
                }
                .into_any()
            } else {
                view! {
                    <MainAction
                        label=t_string!(i18n, check_in.make)
                        disabled=busy
                        on_tap=move |_| backend.act(Action::CheckIn(habit))
                    />
                }
                .into_any()
            };
            view! {
                <Message title lead is_alert>
                    {action}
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
                        // The notifications are the only settings so far.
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
fn words(
    i18n: I18nContext<Locale>,
    mood: Mood,
    celebration: Option<Celebration>,
) -> (&'static str, &'static str) {
    match mood {
        Mood::Ready => (
            t_string!(i18n, check_in.invite),
            t_string!(i18n, check_in.invite_lead),
        ),
        Mood::Asleep => (
            t_string!(i18n, check_in.night),
            t_string!(i18n, check_in.night_lead),
        ),
        Mood::Happy => {
            let title = match celebration {
                Some(Celebration::Leaves) => t_string!(i18n, check_in.celebrated.leaves),
                Some(Celebration::Dance) => t_string!(i18n, check_in.celebrated.dance),
                Some(Celebration::Fireflies) => t_string!(i18n, check_in.celebrated.fireflies),
                Some(Celebration::Birds) => t_string!(i18n, check_in.celebrated.birds),
                Some(Celebration::Somersault) => t_string!(i18n, check_in.celebrated.somersault),
                None => t_string!(i18n, check_in.done),
            };
            (title, t_string!(i18n, check_in.done_lead))
        }
    }
}
