//! Everything the owner can set, on one page.

use crate::{
    app::Backend,
    days::{Days, HomeWeekdaysSetting},
    fuel_list::NotesInNudgesSetting,
    movement_places::MovementPlacesSetting,
    notifications::{Notifications, Status},
    notifications_view::NotificationsView,
    pages::Pages,
    push_log::PushLog,
    setting_fields::Changes,
    test_week::TestWeek,
    times::TimesAndTargets,
    vacation::Vacation,
};
use leptos::prelude::*;
use mavie_rules::PushTrouble;

#[component]
pub fn Settings(
    notifications: Notifications,
    #[prop(into)] push_trouble: Signal<Option<PushTrouble>>,
    backend: Backend,
    changes: Changes,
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
            <HomeWeekdaysSetting backend changes />
            <Days backend />
            <Vacation backend changes />
            <MovementPlacesSetting changes />
            <TimesAndTargets changes pages />
            <NotesInNudgesSetting changes />
        </div>
    }
}
