//! Everything the owner can set, on one page.

use crate::{
    anime::AnimeSetting,
    app::Backend,
    days::Days,
    notifications::{Notifications, Status},
    notifications_view::NotificationsView,
    pages::Pages,
    push_log::PushLog,
    test_week::TestWeek,
    theme::ThemeSetting,
};
use leptos::prelude::*;
use mavie_rules::PushTrouble;

#[component]
pub fn Settings(
    notifications: Notifications,
    #[prop(into)] push_trouble: Signal<Option<PushTrouble>>,
    backend: Backend,
    pages: Pages,
) -> impl IntoView {
    let screen = backend.screen;
    // A new screen comes each time the app resumes, mostly with the same in it.
    let ends = Memo::new(move |_| screen.with(|screen| screen.as_ref()?.test_week_ends));
    let logs = Memo::new(move |_| {
        screen.with(|screen| {
            screen
                .as_ref()
                .map(|screen| screen.test_logs.clone())
                .unwrap_or_default()
        })
    });
    let can_start = Memo::new(move |_| notifications.status.get() == Status::On);

    view! {
        <div class="grid shrink-0 grid-cols-1 gap-3">
            <NotificationsView notifications push_trouble backend />
            <TestWeek ends can_start backend />
            <PushLog logs />
            <Days backend />
            <ThemeSetting backend />
            <AnimeSetting backend pages />
        </div>
    }
}
