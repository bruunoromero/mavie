use crate::{
    api::{ApiError, LOGIN_URL, fetch_screen},
    i18n::*,
};
use leptos::prelude::*;
use mavie_rules::{Habit, Screen};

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
    let screen = LocalResource::new(fetch_screen);
    document().set_title(t_string!(i18n, app_name));

    view! {
        <main>
            <h1>{t!(i18n, app_name)}</h1>
            <Suspense fallback=move || {
                view! { <p>{t!(i18n, loading)}</p> }
            }>
                {move || Suspend::new(async move {
                    match screen.await {
                        Ok(screen) => view! { <ScreenView screen /> }.into_any(),
                        Err(ApiError::SignedOut) => view! { <SignIn /> }.into_any(),
                        Err(ApiError::Unavailable) => view! { <p role="alert">{t!(i18n, load_failed)}</p> }.into_any(),
                    }
                })}
            </Suspense>
        </main>
    }
}

#[component]
fn SignIn() -> impl IntoView {
    let i18n = use_i18n();
    // The backend adds this when a login did not work out.
    let problem = match window().location().search().as_deref() {
        Ok("?login=refused") => Some(t_string!(i18n, login.refused)),
        Ok("?login=failed") => Some(t_string!(i18n, login.failed)),
        _ => None,
    };

    view! {
        {problem.map(|problem| view! { <p role="alert">{problem}</p> })}
        <p>{t!(i18n, login.intro)}</p>
        <a class="button" href=LOGIN_URL>
            {t!(i18n, login.button)}
        </a>
    }
}

#[component]
fn ScreenView(screen: Screen) -> impl IntoView {
    let i18n = use_i18n();
    let habit = match screen.habit {
        Habit::Movement => t_string!(i18n, habit.movement),
    };

    view! { <h2>{habit}</h2> }
}
