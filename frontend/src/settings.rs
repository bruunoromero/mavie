//! Everything the owner can set, on one page.

use crate::{
    account::AccountNav,
    app::Backend,
    days::{Days, HomeWeekdaysSetting},
    fuel_list::NotesInNudgesSetting,
    invitations::{Invitations, InvitationsNav},
    notifications::Notifications,
    notifications_view::NotificationsView,
    pages::Pages,
    setting_fields::Changes,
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
    invitations: Invitations,
    pages: Pages,
) -> impl IntoView {
    view! {
        <div class="grid shrink-0 grid-cols-1 gap-3">
            <NotificationsView notifications push_trouble />
            <HomeWeekdaysSetting backend changes />
            <Days backend changes />
            <Vacation backend changes />
            <TimesAndTargets changes pages />
            <NotesInNudgesSetting changes />
            <InvitationsNav invitations />
            <AccountNav pages />
        </div>
    }
}
