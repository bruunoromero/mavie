//! Everything the owner can set, on one page.

use crate::{
    account::AccountNav,
    app::Backend,
    components::{SettingsFooter, SettingsGroup, SettingsSection},
    days::{Days, HomeWeekdaysSetting},
    fuel_list::NotesInNudgesSetting,
    i18n::*,
    invitations::{Invitations, InvitationsNav},
    notifications::Notifications,
    notifications_view::NotificationsView,
    pages::Pages,
    setting_fields::{Changes, SwitchRow},
    times::TimesAndTargets,
    vacation::Vacation,
};
use leptos::prelude::*;
use mavie_rules::{PushTrouble, Setting};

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
            <UsageSetting backend changes />
            <InvitationsNav invitations />
            <AccountNav pages />
        </div>
    }
}

#[component]
fn UsageSetting(backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <SettingsSection title=t_string!(i18n, settings.usage)>
            <UsageSwitch backend changes />
        </SettingsSection>
    }
}

/// Whether the Host learns that something happened, here and in the welcome. What is measured is in
/// `docs/measuring.md`, and these words must stay true to it.
#[component]
pub fn UsageSwitch(backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let wanted = changes.wanted(
        |setting| match setting {
            Setting::MeasuresUse(measures) => Some(measures),
            _ => None,
        },
        |settings| settings.measures_use,
    );
    let on_toggle = move |_| {
        if let Some(measures) = wanted.get_untracked() {
            changes.want(Setting::MeasuresUse(!measures));
        }
    };
    view! {
        <SettingsGroup>
            <SwitchRow
                label=t_string!(i18n, settings.measures_use)
                is_on=Signal::derive(move || wanted.get().unwrap_or_default())
                disabled=Signal::derive(move || backend.busy.get())
                on_toggle
            />
        </SettingsGroup>
        <SettingsFooter text=t_string!(i18n, settings.usage_intro) />
    }
}
