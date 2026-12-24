use crate::{
    api::{ApiError, LOGIN_URL, fetch_screen, send_action},
    clock::now,
    fuel_drafts::Drafts,
    fuel_editor::{self, FuelEditor},
    fuel_list::FuelList,
    i18n::*,
    notifications::{Notifications, had_pushes},
    notifications_view::{NotificationsView, PushTroubleView},
    pages::Pages,
    receipts::{report, watch_for_reports},
    updates::watch_for_updates,
};
use jiff::Zoned;
use leptos::{ev, prelude::*, task::spawn_local};
use mavie_rules::{Action, Habit, Page, PushRepair, Screen};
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
    let drafts = Drafts::new(screen);
    // Signing in again, or closing the app, ends up here with the note still unfinished.
    // A login that didn't work out has something to say first, in the address.
    let is_plain_address = location().search().is_ok_and(|search| search.is_empty());
    if is_plain_address
        && untrack(|| pages.current()) == Page::Home
        && untrack(|| drafts.open()).is_some_and(|draft| draft.is_changed())
    {
        pages.open(Page::WriteFuel);
    }
    let load = move || {
        backend.ask(None);
        notifications.refresh();
        report();
    };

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
    let push_repair = move || screen.with(|screen| screen.as_ref().map(Screen::push_repair));
    Effect::new(move |asking: Option<bool>| {
        let asking = asking.unwrap_or(false);
        if !notifications.just_saved.get() || busy.get() {
            return asking;
        }
        if !asking && untrack(push_repair) == Some(PushRepair::SubscribeAnew) {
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
    let repair = move || match untrack(push_repair) {
        Some(PushRepair::SubscribeAnew) => notifications.repair(),
        Some(PushRepair::Subscribe) | None => notifications.allow(),
    };

    let can_retry = move || {
        matches!(
            problem.get(),
            Some(Problem::NoScreen(ApiError::Offline | ApiError::Failed))
        )
    };

    let is_writing = Memo::new(move |_| {
        let signed_out = Some(Problem::NoScreen(ApiError::SignedOut));
        pages.current() == Page::WriteFuel && problem.get() != signed_out
    });
    // Only when it was open before: after a login that failed, the draft must still open
    // once one works.
    Effect::new(move |was_open: Option<bool>| {
        let is_open = pages.current() == Page::WriteFuel;
        if was_open == Some(true) && !is_open {
            drafts.close();
        }
        is_open
    });
    Effect::new(move |_| {
        if drafts.settle() && untrack(|| pages.current()) == Page::WriteFuel {
            pages.replace(Page::Fuel);
        }
    });

    let outdated = watch_for_updates();
    Effect::new(move |_| {
        // Never in the middle of a check-in, of allowing notifications or of typing.
        if outdated.get() && !busy.get() && !notifications.busy.get() && !is_writing.get() {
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
                // The editor is below, apart from what the backend says.
                _ if is_writing.get() => ().into_any(),
                Some(screen) => {
                    match pages.current() {
                        Page::Home => view! { <ScreenView screen backend drafts pages /> }.into_any(),
                        Page::Fuel => {
                            view! { <FuelList screen backend drafts pages /> }.into_any()
                        }
                        Page::WriteFuel => ().into_any(),
                        Page::Notifications => {
                            view! { <NotificationsView notifications push_trouble backend pages /> }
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
                        Problem::TooLate => Some(t_string!(i18n, fuel.too_late)),
                        Problem::MaybeNotSent => Some(t_string!(i18n, notifications.not_sent)),
                    }
                }}
            </p>
            <Show when=move || is_writing.get()>
                <FuelEditor drafts backend pages />
            </Show>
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
    /// The last action no longer makes sense, and trying again won't help.
    TooLate,
    /// Nobody knows whether the test push was sent, and no screen can tell.
    MaybeNotSent,
}

/// What the backend last said, and the one request that may be running.
#[derive(Clone, Copy)]
pub struct Backend {
    /// Only ever holds an answer that nothing has cast doubt on since.
    pub screen: RwSignal<Option<Screen>>,
    problem: RwSignal<Option<Problem>>,
    pub busy: RwSignal<bool>,
    /// Whether the last request was for a test push, and it was sent.
    pub test_sent: RwSignal<bool>,
    /// An action that may not have been saved, and when it was taken. The next screen
    /// tells.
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

    pub fn act(self, action: Action) {
        self.ask(Some(action));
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
            let is_test = action == Some(Action::SendTest);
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
            self.test_sent.set(is_fine && is_test);
            self.busy.set(false);
        });
    }

    /// When saving fails, only the answer may have got lost. So the old screen goes, and
    /// a new one is loaded to find out.
    async fn save(self, action: Action, asked: &Zoned) -> Result<Screen, ApiError> {
        match send_action(&action).await {
            Err(ApiError::Offline | ApiError::Failed) => {
                self.unsure.set_value(Some((action, asked.clone())));
                self.screen.set(None);
                self.problem.set(None);
                fetch_screen().await
            }
            Ok(screen) => {
                if screen.is_too_late(&action) {
                    self.unsure.set_value(Some((action, asked.clone())));
                }
                Ok(screen)
            }
            answer => answer,
        }
    }

    fn show(self, answer: Result<Screen, ApiError>) {
        match answer {
            Ok(fresh) => {
                let unsure = self.unsure.try_update_value(Option::take).flatten();
                self.problem.set(match unsure {
                    Some((action, _)) if fresh.is_too_late(&action) => Some(Problem::TooLate),
                    Some((action, _)) if fresh.cannot_tell(&action) => Some(Problem::MaybeNotSent),
                    Some((action, at)) if fresh.lacks(&action, &at) => Some(Problem::NotSaved),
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
fn ScreenView(screen: Screen, backend: Backend, drafts: Drafts, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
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
                    on:click=move |_| backend.act(Action::UndoCheckIn(habit))
                >
                    {t!(i18n, check_in.undo)}
                </button>
            }
                .into_any()
        } else {
            view! {
                <button disabled=busy on:click=move |_| backend.act(Action::CheckIn(habit))>
                    {t!(i18n, check_in.make)}
                </button>
            }
                .into_any()
        }}
        <button class="quiet" on:click=move |_| fuel_editor::write_new(drafts, pages)>
            {t!(i18n, fuel.write)}
        </button>
        <button class="quiet" on:click=move |_| pages.open(Page::Fuel)>
            {t!(i18n, fuel.title)}
        </button>
        <button class="quiet" on:click=move |_| pages.open(Page::Notifications)>
            {t!(i18n, notifications.title)}
        </button>
    }
}
