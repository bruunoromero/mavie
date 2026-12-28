//! What the owner sees about notifications: the first question, their settings, and the
//! warning when they stop.

use crate::{
    components::{
        Banner, BannerAction, QuietAction, SettingsAction, SettingsFooter, SettingsGroup,
        SettingsRow, SettingsSection,
    },
    i18n::*,
    notifications::{Notifications, Status},
};
use leptos::prelude::*;
use mavie_rules::PushTrouble;

/// Says that pushes stopped working, with one tap to repair them where that is possible.
#[component]
pub fn PushTroubleView(
    trouble: PushTrouble,
    #[prop(into)] busy: Signal<bool>,
    repair: impl Fn() + Copy + Send + 'static,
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
            Some(t_string!(i18n, notifications.turn_on_again)),
        ),
        PushTrouble::Blocked => (t_string!(i18n, notifications.refused), None),
    };

    view! {
        <Banner attr:role="alert">
            <p class="grow basis-44 text-pretty">{explanation}</p>
            {button
                .map(|label| {
                    view! { <BannerAction label disabled=busy on_tap=move |_| repair() /> }
                })}
        </Banner>
    }
}

/// Asks a new phone's owner for notifications, next to what they came for. Whoever puts it
/// off finds the same in the settings.
#[component]
pub fn PushInvitationView(notifications: Notifications) -> impl IntoView {
    let i18n = use_i18n();
    let busy = notifications.busy;
    view! {
        <Banner>
            <div class="basis-full">
                <h2 class="text-lead font-semibold text-balance">
                    {t!(i18n, notifications.invite)}
                </h2>
                <p class="text-pretty">{t!(i18n, notifications.invite_lead)}</p>
            </div>
            <BannerAction
                label=t_string!(i18n, notifications.allow)
                disabled=busy
                on_tap=move |_| notifications.allow()
            />
            // In the middle of what is left, also below the other once the text is large.
            <div class="grid grow">
                <QuietAction
                    label=t_string!(i18n, notifications.not_now)
                    disabled=busy
                    on_tap=move |_| notifications.put_off()
                />
            </div>
        </Banner>
    }
}

/// Whether this phone allows notifications, and where the owner allows them. Why they stopped
/// working is already said above every page, so it isn't explained here again.
#[component]
pub fn NotificationsView(
    notifications: Notifications,
    #[prop(into)] push_trouble: Signal<Option<PushTrouble>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let setting_up = notifications.busy;
    // It is looked up again each time the app resumes, mostly with the same result.
    let status = Memo::new(move |_| notifications.status.get());
    let has_trouble = Memo::new(move |_| push_trouble.get().is_some());

    let standing = move || match status.get() {
        Status::Checking => t_string!(i18n, loading),
        Status::NotInstalled | Status::Unsupported => t_string!(i18n, notifications.unavailable),
        Status::NotAsked => t_string!(i18n, notifications.off),
        Status::Refused => t_string!(i18n, notifications.blocked),
        Status::On if !has_trouble.get() => t_string!(i18n, notifications.on),
        Status::On | Status::Failed => t_string!(i18n, notifications.failing),
    };
    let allow = move || {
        (status.get() == Status::NotAsked && !has_trouble.get()).then(|| {
            view! {
                <SettingsAction
                    label=t_string!(i18n, notifications.allow)
                    is_tinted=true
                    attr:aria-disabled=move || setting_up.get().to_string()
                    on_tap=move |_| notifications.allow()
                />
            }
        })
    };
    let footer = move || {
        if has_trouble.get() {
            return None;
        }
        let text = match status.get() {
            Status::Checking | Status::Failed | Status::On => return None,
            Status::NotInstalled => t_string!(i18n, notifications.not_installed),
            Status::Unsupported => t_string!(i18n, notifications.unsupported),
            Status::Refused => t_string!(i18n, notifications.refused),
            Status::NotAsked => t_string!(i18n, notifications.intro),
        };
        Some(view! { <SettingsFooter text /> })
    };

    view! {
        <SettingsSection title=t_string!(i18n, notifications.title)>
            <SettingsGroup>
                <SettingsRow label=t_string!(i18n, notifications.this_device)>{standing}</SettingsRow>
                {allow}
            </SettingsGroup>
            {footer}
        </SettingsSection>
    }
}
