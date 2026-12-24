use crate::{
    api::{ApiError, LOGIN_URL, fetch_screen, send_action},
    i18n::*,
};
use leptos::{ev, prelude::*, task::spawn_local};
use mavie_rules::{Action, Habit, Screen};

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

    let load = move || ask(fetch_screen(), Problem::Load, screen, problem, busy);
    let act = move |action| ask(send_action(action), Problem::Save, screen, problem, busy);

    load();
    // A Home Screen app is resumed rather than reopened, possibly on another day.
    let resumed = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
            load();
        }
    });
    on_cleanup(move || resumed.remove());

    view! {
        <main>
            <h1>{t!(i18n, app_name)}</h1>
            {move || match screen.get() {
                Some(screen) => view! { <ScreenView screen busy act /> }.into_any(),
                None if matches!(problem.get(), Some(Problem::SignedOut)) => {
                    view! { <SignIn /> }.into_any()
                }
                None if problem.get().is_none() => view! { <p>{t!(i18n, loading)}</p> }.into_any(),
                None => ().into_any(),
            }}
            <p role="alert">
                {move || {
                    match problem.get()? {
                        Problem::Load => Some(t_string!(i18n, load_failed)),
                        Problem::Save => Some(t_string!(i18n, save_failed)),
                        Problem::SignedOut => login_problem(i18n),
                    }
                }}
            </p>
        </main>
    }
}

/// What the owner tried that didn't work.
#[derive(Clone, Copy)]
enum Problem {
    Load,
    Save,
    SignedOut,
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
    on_failure: Problem,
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
            Err(ApiError::SignedOut) => {
                screen.set(None);
                problem.set(Some(Problem::SignedOut));
            }
            Err(ApiError::Unavailable) => problem.set(Some(on_failure)),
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
