//! Everything the owner can set, on one page.

use crate::{
    app::Backend,
    days::{Days, HomeWeekdaysSetting},
    fuel_list::NotesInNudgesSetting,
    movement_places::MovementPlacesSetting,
    notifications::Notifications,
    notifications_view::NotificationsView,
    pages::Pages,
    setting_fields::Changes,
    times::TimesAndTargets,
    vacation::Vacation,
    workout_plan::WorkoutPlanSetting,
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
    view! {
        <div class="grid shrink-0 grid-cols-1 gap-3">
            <NotificationsView notifications push_trouble />
            <HomeWeekdaysSetting backend changes />
            <Days backend changes />
            <Vacation backend changes />
            <MovementPlacesSetting changes />
            <WorkoutPlanSetting backend pages />
            <TimesAndTargets changes pages />
            <NotesInNudgesSetting changes />
        </div>
    }
}
