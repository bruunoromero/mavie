use crate::{
    api::{ApiError, LOGIN_URL, fetch_screen, send_action},
    clock::now,
    i18n::*,
    updates::watch_for_updates,
};
use jiff::Zoned;
use leptos::{ev, prelude::*, task::spawn_local};
use mavie_rules::{Action, Habit, Screen};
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
    let load = move || backend.ask(None);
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

    let can_retry = move || {
        matches!(
            problem.get(),
            Some(Problem::NoScreen(ApiError::Offline | ApiError::Failed))
        )
    };

    let outdated = watch_for_updates();
    Effect::new(move |_| {
        // Never in the middle of a check-in.
        if outdated.get() && !busy.get() {
            _ = location().reload();
        }
    });

    view! {
        <main>
            <h1>{t!(i18n, app_name)}</h1>
            {move || match screen.get() {
                Some(screen) => view! { <ScreenView screen busy act /> }.into_any(),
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
}

/// What the backend last said, and the one request that may be running.
#[derive(Clone, Copy)]
struct Backend {
    /// Only ever holds an answer that nothing has cast doubt on since.
    screen: RwSignal<Option<Screen>>,
    problem: RwSignal<Option<Problem>>,
    busy: RwSignal<bool>,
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
                let not_saved = unsure.is_some_and(|(action, at)| fresh.lacks(action, &at));
                self.problem.set(not_saved.then_some(Problem::NotSaved));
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
    }
}
