use crate::{
    api::{ApiError, LOGIN_URL, fetch_screen, send_action},
    i18n::*,
    updates::watch_for_updates,
};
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

    // Only ever holds what the backend answered, so nothing unsaved looks saved.
    let screen = RwSignal::new(None::<Screen>);
    let problem = RwSignal::new(None::<Problem>);
    let busy = RwSignal::new(false);

    let load = move || ask(fetch_screen(), Attempt::Load, screen, problem, busy);
    let act = move |action| ask(send_action(action), Attempt::Save, screen, problem, busy);

    load();
    // Says so as soon as the connection is lost, then keeps trying until it is back.
    let offline = window_event_listener(ev::offline, move |_| load());
    let retry = move || {
        let offline = Some((Attempt::Load, ApiError::Offline));
        if problem.get_untracked() == offline && !document().hidden() {
            load();
        }
    };
    let retries = set_interval_with_handle(retry, RETRY_EVERY);
    // A Home Screen app is resumed rather than reopened, possibly on another day.
    let resumed = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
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
            Some((Attempt::Load, ApiError::Offline | ApiError::Failed))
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
                None if matches!(problem.get(), Some((_, ApiError::SignedOut))) => {
                    view! { <SignIn /> }.into_any()
                }
                None if problem.get().is_none() => view! { <p>{t!(i18n, loading)}</p> }.into_any(),
                None => ().into_any(),
            }}
            <p role="alert">
                {move || {
                    match problem.get()? {
                        (_, ApiError::SignedOut) => login_problem(i18n),
                        (Attempt::Load, ApiError::Offline) => Some(t_string!(i18n, load_offline)),
                        (Attempt::Load, ApiError::Failed) => Some(t_string!(i18n, load_failed)),
                        (Attempt::Save, ApiError::Offline) => Some(t_string!(i18n, save_offline)),
                        (Attempt::Save, ApiError::Failed) => Some(t_string!(i18n, save_failed)),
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

/// What didn't work, and why.
type Problem = (Attempt, ApiError);

#[derive(Clone, Copy, PartialEq)]
enum Attempt {
    Load,
    Save,
}

/// Why the last login did not work out, which the backend adds to the address.
fn login_problem(i18n: leptos_i18n::I18nContext<Locale>) -> Option<&'static str> {
    match window().location().search().as_deref() {
        Ok("?login=refused") => Some(t_string!(i18n, login.refused)),
        Ok("?login=failed") => Some(t_string!(i18n, login.failed)),
        _ => None,
    }
}

/// Sends one request at a time and shows its answer. A tap while busy is dropped.
fn ask(
    request: impl Future<Output = Result<Screen, ApiError>> + 'static,
    attempt: Attempt,
    screen: RwSignal<Option<Screen>>,
    problem: RwSignal<Option<Problem>>,
    busy: RwSignal<bool>,
) {
    if busy.get_untracked() {
        return;
    }
    busy.set(true);
    spawn_local(async move {
        match request.await {
            Ok(fresh) => {
                screen.set(Some(fresh));
                problem.set(None);
            }
            Err(error) => {
                // What was loaded before may be from another day, or the owner is signed out.
                if attempt == Attempt::Load || error == ApiError::SignedOut {
                    screen.set(None);
                }
                problem.set(Some((attempt, error)));
            }
        }
        busy.set(false);
    });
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
