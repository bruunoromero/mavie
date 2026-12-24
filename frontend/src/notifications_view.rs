//! What the owner sees about notifications: the page, and the warning when they stop.

use crate::{
    app::Backend,
    i18n::*,
    notifications::{Notifications, Status},
    pages::Pages,
    push_log::PushLog,
    test_week::TestWeek,
};
use leptos::prelude::*;
use mavie_rules::{Action, Page, PushTrouble};

/// Says that pushes stopped working, with one tap to repair them where that is possible.
#[component]
pub fn PushTroubleView(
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
pub fn NotificationsView(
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
