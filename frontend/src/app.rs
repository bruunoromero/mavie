use crate::{
    api::{Unavailable, fetch_screen, send_action},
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

    let load = move || ask(fetch_screen(), Problem::Load, screen, problem, busy);
    let act = move |action| ask(send_action(action), Problem::Save, screen, problem, busy);

    load();
    // Says so as soon as the connection is lost, then keeps trying until it is back.
    let offline = window_event_listener(ev::offline, move |_| load());
    let retry = move || {
        let is_offline = matches!(
            problem.get_untracked(),
            Some(Problem::Load(Unavailable::Offline))
        );
        if is_offline && !document().hidden() {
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
                None if problem.get().is_none() => view! { <p>{t!(i18n, loading)}</p> }.into_any(),
                None => ().into_any(),
            }}
            <p role="alert">
                {move || {
                    problem
                        .get()
                        .map(|problem| match problem {
                            Problem::Load(Unavailable::Offline) => t_string!(i18n, load_offline),
                            Problem::Load(Unavailable::Failed) => t_string!(i18n, load_failed),
                            Problem::Save(Unavailable::Offline) => t_string!(i18n, save_offline),
                            Problem::Save(Unavailable::Failed) => t_string!(i18n, save_failed),
                        })
                }}
            </p>
            <Show when=move || matches!(problem.get(), Some(Problem::Load(_)))>
                <button disabled=busy on:click=move |_| load()>
                    {t!(i18n, retry)}
                </button>
            </Show>
        </main>
    }
}

/// What the owner tried that didn't work.
#[derive(Clone, Copy)]
enum Problem {
    Load(Unavailable),
    Save(Unavailable),
}

/// Sends one request at a time and shows its answer. A tap while busy is dropped.
fn ask(
    request: impl Future<Output = Result<Screen, Unavailable>> + 'static,
    on_failure: fn(Unavailable) -> Problem,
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
            Err(reason) => {
                let failure = on_failure(reason);
                // What was on screen may be from another day, so it goes away.
                if matches!(failure, Problem::Load(_)) {
                    screen.set(None);
                }
                problem.set(Some(failure));
            }
        }
        busy.set(false);
    });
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
