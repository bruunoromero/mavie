use crate::{
    api::{Unavailable, fetch_screen},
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
                        Err(Unavailable) => view! { <p role="alert">{t!(i18n, load_failed)}</p> }.into_any(),
                    }
                })}
            </Suspense>
        </main>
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
