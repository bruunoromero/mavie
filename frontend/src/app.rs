use crate::{
    api::{ApiError, LOGIN_URL, fetch_screen, send_action},
    clock::now,
    i18n::*,
    notifications::{Notifications, Status, had_pushes},
    pages::Pages,
    push_log::PushLog,
    receipts::{report, watch_for_reports},
    test_week::TestWeek,
    updates::watch_for_updates,
};
use jiff::Zoned;
use leptos::{ev, prelude::*, task::spawn_local};
use mavie_rules::{Action, Habit, Page, PushTrouble, Screen};
use std::time::Duration;

const RETRY_EVERY: Duration = Duration::from_secs(5);

#[component]
pub fn App() -> impl IntoView {
    view! {
        <I18nContextProvider>
            <Home />
        </I18nContextProvider>
    }
}

#[component]
fn Home() -> impl IntoView {
    let i18n = use_i18n();
    document().set_title(t_string!(i18n, app_name));

    let backend = Backend::new();
    let Backend {
        screen,
        problem,
        busy,
        ..
    } = backend;
    let notifications = Notifications::new();
    let pages = Pages::new();
    let load = move || {
        backend.ask(None);
        notifications.refresh();
        report();
    };
    let act = move |action| backend.ask(Some(action));

    load();
    // Says so as soon as the connection is lost, then keeps trying until it is back.
    let offline = window_event_listener(ev::offline, move |_| load());
    let retry = move || {
        let offline = Some(Problem::NoScreen(ApiError::Offline));
        if problem.get_untracked() == offline && !document().hidden() {
            load();
        }
    };
    let retries = set_interval_with_handle(retry, RETRY_EVERY);
    // A Home Screen app is resumed rather than reopened, possibly on another day.
    let resumed = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
            backend.forget_another_day();
            load();
        }
    });
    on_cleanup(move || {
        offline.remove();
        if let Ok(retries) = retries {
            retries.clear();
        }
        resumed.remove();
    });

    // A screen may be older than the subscription it calls broken, so ask again before
    // saying so. The effect's own value is whether that request is running.
    let calls_broken =
        move || screen.with(|screen| screen.as_ref().is_some_and(|screen| screen.pushes_broken));
    Effect::new(move |asking: Option<bool>| {
        let asking = asking.unwrap_or(false);
        if !notifications.just_saved.get() || busy.get() {
            return asking;
        }
        if !asking && untrack(calls_broken) {
            backend.ask(None);
            return true;
        }
        notifications.just_saved.set(false);
        false
    });
    let reported = watch_for_reports();
    Effect::new(move |_| {
        // The current screen may be older than what was just reported.
        if reported.get() && !busy.get() {
            reported.set(false);
            backend.ask(None);
        }
    });
    let push_trouble = Memo::new(move |_| {
        let permission = notifications.status.get().permission()?;
        let trouble = screen.with(|screen| {
            screen
                .as_ref()
                .and_then(|screen| screen.push_trouble(permission, had_pushes()))
        });
        trouble.filter(|_| !notifications.just_saved.get())
    });
    let repair = move || {
        if untrack(calls_broken) {
            notifications.repair();
        } else {
            notifications.allow();
        }
    };

    let can_retry = move || {
        matches!(
            problem.get(),
            Some(Problem::NoScreen(ApiError::Offline | ApiError::Failed))
        )
    };

    let outdated = watch_for_updates();
    Effect::new(move |_| {
        // Never in the middle of a check-in, or of allowing notifications.
        if outdated.get() && !busy.get() && !notifications.busy.get() {
            _ = location().reload();
        }
    });

    view! {
        <main>
            <h1>{t!(i18n, app_name)}</h1>
            {move || {
                push_trouble
                    .get()
                    .map(|trouble| {
                        view! { <PushTroubleView trouble busy=notifications.busy repair /> }
                    })
            }}
            {move || match screen.get() {
                Some(screen) => {
                    match pages.current() {
                        Page::Home => view! { <ScreenView screen busy pages act /> }.into_any(),
                        Page::Notifications => {
                            view! { <NotificationsView notifications push_trouble backend pages act /> }
                                .into_any()
                        }
                    }
                }
                None if problem.get() == Some(Problem::NoScreen(ApiError::SignedOut)) => {
                    view! { <SignIn /> }.into_any()
                }
                None if problem.get().is_none() => view! { <p>{t!(i18n, loading)}</p> }.into_any(),
                None => ().into_any(),
            }}
            <p role="alert">
                {move || {
                    match problem.get()? {
                        Problem::NoScreen(ApiError::SignedOut) => login_problem(i18n),
                        Problem::NoScreen(ApiError::Offline) => Some(t_string!(i18n, load_offline)),
                        Problem::NoScreen(ApiError::Failed) => Some(t_string!(i18n, load_failed)),
                        Problem::NotSaved => Some(t_string!(i18n, save_failed)),
                        Problem::MaybeNotSent => Some(t_string!(i18n, notifications.not_sent)),
                    }
                }}
            </p>
            <Show when=move || can_retry()>
                <button disabled=busy on:click=move |_| load()>
                    {t!(i18n, retry)}
                </button>
            </Show>
        </main>
    }
}

/// Why the last login did not work out. The backend adds these to the address, in
/// `protect` in `backend/src/auth/mod.rs`; keep both ends the same.
fn login_problem(i18n: leptos_i18n::I18nContext<Locale>) -> Option<&'static str> {
    match window().location().search().as_deref() {
        Ok("?login=refused") => Some(t_string!(i18n, login.refused)),
        Ok("?login=failed") => Some(t_string!(i18n, login.failed)),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Problem {
    /// There is no screen to show.
    NoScreen(ApiError),
    /// The screen shows that the last action was not saved.
    NotSaved,
    /// Nobody knows whether the test push was sent, and no screen can tell.
    MaybeNotSent,
}

/// What the backend last said, and the one request that may be running.
#[derive(Clone, Copy)]
struct Backend {
    /// Only ever holds an answer that nothing has cast doubt on since.
    screen: RwSignal<Option<Screen>>,
    problem: RwSignal<Option<Problem>>,
    busy: RwSignal<bool>,
    /// Whether the last request was for a test push, and it was sent.
    test_sent: RwSignal<bool>,
    /// An action that may or may not have been saved, and when it was taken. The next
    /// screen tells.
    unsure: StoredValue<Option<(Action, Zoned)>>,
}

impl Backend {
    fn new() -> Self {
        Self {
            screen: RwSignal::new(None),
            problem: RwSignal::new(None),
            busy: RwSignal::new(false),
            test_sent: RwSignal::new(false),
            unsure: StoredValue::new(None),
        }
    }

    /// Takes the owner's action, if there is one, and shows the screen that follows.
    /// One request runs at a time: a tap while busy is dropped.
    fn ask(self, action: Option<Action>) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.test_sent.set(false);
        spawn_local(async move {
            let asked = now();
            let answer = match action {
                Some(action) => self.save(action, &asked).await,
                None => fetch_screen().await,
            };
            let answer = match answer {
                // The phone slept until another day before the answer got here.
                Ok(old) if old.is_for(&asked) && !old.is_for(&now()) => fetch_screen().await,
                answer => answer,
            };
            self.show(answer);
            let is_fine = self.problem.get_untracked().is_none();
            self.test_sent
                .set(is_fine && action == Some(Action::SendTest));
            self.busy.set(false);
        });
    }

    /// When saving fails, only the answer may have got lost. So the old screen goes, and
    /// a new one is loaded to find out.
    async fn save(self, action: Action, asked: &Zoned) -> Result<Screen, ApiError> {
        match send_action(action).await {
            Err(ApiError::Offline | ApiError::Failed) => {
                self.unsure.set_value(Some((action, asked.clone())));
                self.screen.set(None);
                self.problem.set(None);
                fetch_screen().await
            }
            answer => answer,
        }
    }

    fn show(self, answer: Result<Screen, ApiError>) {
        match answer {
            Ok(fresh) => {
                let unsure = self.unsure.try_update_value(Option::take).flatten();
                self.problem.set(match unsure {
                    // The screen says what is wrong and how to repair it.
                    Some((Action::SendTest, _)) if fresh.pushes_broken => None,
                    Some((Action::SendTest, _)) => Some(Problem::MaybeNotSent),
                    Some((action, at)) if fresh.lacks(action, &at) => Some(Problem::NotSaved),
                    _ => None,
                });
                self.screen.set(Some(fresh));
            }
            Err(error) => {
                self.screen.set(None);
                self.problem.set(Some(Problem::NoScreen(error)));
            }
        }
    }

    /// Yesterday's check-in must not pass for today's while a new screen loads.
    fn forget_another_day(self) {
        let is_old = |screen: &Option<Screen>| screen.as_ref().is_some_and(|s| !s.is_for(&now()));
        if self.screen.with_untracked(is_old) {
            self.screen.set(None);
            self.problem.set(None);
        }
    }
}

#[component]
fn SignIn() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <p>{t!(i18n, login.intro)}</p>
        <a class="button" href=LOGIN_URL>
            {t!(i18n, login.button)}
        </a>
    }
}

#[component]
fn ScreenView(
    screen: Screen,
    #[prop(into)] busy: Signal<bool>,
    pages: Pages,
    act: impl Fn(Action) + Copy + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let habit = screen.habit;
    let name = match habit {
        Habit::Movement => t_string!(i18n, habit.movement),
    };

    view! {
        <h2>{name}</h2>
        {if screen.checked_in {
            view! {
                <p class="done">{t!(i18n, check_in.done)}</p>
                <button
                    class="quiet"
                    disabled=busy
                    on:click=move |_| act(Action::UndoCheckIn(habit))
                >
                    {t!(i18n, check_in.undo)}
                </button>
            }
                .into_any()
        } else {
            view! {
                <button disabled=busy on:click=move |_| act(Action::CheckIn(habit))>
                    {t!(i18n, check_in.make)}
                </button>
            }
                .into_any()
        }}
        <button class="quiet" on:click=move |_| pages.open(Page::Notifications)>
            {t!(i18n, notifications.title)}
        </button>
    }
}

/// Says that pushes stopped working, with one tap to repair them where that is possible.
#[component]
fn PushTroubleView(
    trouble: PushTrouble,
    #[prop(into)] busy: Signal<bool>,
    repair: impl Fn() + Copy + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let (explanation, button) = match trouble {
        PushTrouble::Gone => (
            t_string!(i18n, notifications.gone),
            Some(t_string!(i18n, notifications.repair)),
        ),
        PushTrouble::NotSubscribed => (
            t_string!(i18n, notifications.failed),
            Some(t_string!(i18n, retry)),
        ),
        PushTrouble::Withdrawn => (
            t_string!(i18n, notifications.withdrawn),
            Some(t_string!(i18n, notifications.allow)),
        ),
        PushTrouble::Blocked => (t_string!(i18n, notifications.refused), None),
    };

    view! {
        <section class="trouble" role="alert">
            <p>{explanation}</p>
            {button
                .map(|label| {
                    view! {
                        <button disabled=busy on:click=move |_| repair()>
                            {label}
                        </button>
                    }
                })}
        </section>
    }
}

/// Where the owner allows notifications and tests them.
#[component]
fn NotificationsView(
    notifications: Notifications,
    #[prop(into)] push_trouble: Signal<Option<PushTrouble>>,
    backend: Backend,
    pages: Pages,
    act: impl Fn(Action) + Copy + Send + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let Backend {
        screen,
        busy,
        test_sent,
        ..
    } = backend;
    let setting_up = notifications.busy;

    view! {
        <h2>{t!(i18n, notifications.title)}</h2>
        {move || match notifications.status.get() {
            // It is already above every page.
            _ if push_trouble.get().is_some() => ().into_any(),
            Status::Checking | Status::Failed => view! { <p>{t!(i18n, loading)}</p> }.into_any(),
            Status::NotInstalled => {
                view! { <p>{t!(i18n, notifications.not_installed)}</p> }.into_any()
            }
            Status::Unsupported => view! { <p>{t!(i18n, notifications.unsupported)}</p> }.into_any(),
            Status::NotAsked => {
                view! {
                    <p>{t!(i18n, notifications.intro)}</p>
                    <button disabled=setting_up on:click=move |_| notifications.allow()>
                        {t!(i18n, notifications.allow)}
                    </button>
                }
                    .into_any()
            }
            Status::Refused => view! { <p>{t!(i18n, notifications.refused)}</p> }.into_any(),
            Status::On => {
                view! {
                    <p>{t!(i18n, notifications.on)}</p>
                    <button disabled=busy on:click=move |_| act(Action::SendTest)>
                        {t!(i18n, notifications.test)}
                    </button>
                    <Show when=move || test_sent.get()>
                        <p role="status">{t!(i18n, notifications.sent)}</p>
                    </Show>
                }
                    .into_any()
            }
        }}
        <TestWeek
            ends=Signal::derive(move || screen.with(|s| s.as_ref()?.test_week_ends))
            can_start=Signal::derive(move || notifications.status.get() == Status::On)
            busy
            act
        />
        <button class="quiet" on:click=move |_| pages.open(Page::Home)>
            {t!(i18n, notifications.back)}
        </button>
        <PushLog logs=Signal::derive(move || {
            screen.with(|s| s.as_ref().map(|s| s.test_logs.clone()).unwrap_or_default())
        }) />
    }
}
