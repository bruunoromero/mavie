//! What a new owner goes through on the home before anything else: one screen that says what Mavie
//! does, keeps and measures, a few settings, and pushes. The rules say which one is next
//! (`rules/src/welcome.rs`).

use crate::{
    app::Backend,
    components::{MainAction, QuietAction, SettingsGroup},
    days::HomeWeekdays,
    i18n::*,
    input::is_same_tap,
    pages::leave_field,
    setting_fields::Changes,
    settings::UsageSwitch,
    times::{SilenceFields, SlotFields, WaterTargetFields},
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, WelcomeStep};

/// The title and the line below it.
pub fn words(i18n: I18nContext<Locale>, step: WelcomeStep) -> (&'static str, &'static str) {
    match step {
        WelcomeStep::About => (
            t_string!(i18n, welcome.about),
            t_string!(i18n, welcome.about_lead),
        ),
        WelcomeStep::HomeDays => (
            t_string!(i18n, welcome.home_days),
            t_string!(i18n, welcome.home_days_lead),
        ),
        WelcomeStep::SilentHours => (
            t_string!(i18n, welcome.silence),
            t_string!(i18n, times.silence_intro),
        ),
        WelcomeStep::Slots => (
            t_string!(i18n, welcome.slots),
            t_string!(i18n, welcome.slots_lead),
        ),
        WelcomeStep::Bottle => (
            t_string!(i18n, welcome.bottle),
            t_string!(i18n, welcome.bottle_lead),
        ),
        WelcomeStep::Pushes => (
            t_string!(i18n, welcome.agreed),
            t_string!(i18n, welcome.agreed_lead),
        ),
    }
}

/// What can be changed there, and the ways on and back. Asking for pushes isn't among them: that is
/// the same banner as on any other day, above.
#[component]
pub fn WelcomeActions(step: WelcomeStep, backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let about = (step == WelcomeStep::About).then(|| {
        view! {
            <p class="text-pretty">{t_string!(i18n, welcome.about_stored)}</p>
            <UsageSwitch backend changes />
        }
    });
    let fields = match step {
        WelcomeStep::About | WelcomeStep::Pushes => None,
        WelcomeStep::HomeDays => Some(view! { <HomeWeekdays backend changes /> }.into_any()),
        WelcomeStep::SilentHours => Some(view! { <SilenceFields changes /> }.into_any()),
        WelcomeStep::Slots => Some(view! { <SlotFields changes /> }.into_any()),
        WelcomeStep::Bottle => Some(view! { <WaterTargetFields changes /> }.into_any()),
    };
    let label = match step {
        WelcomeStep::About => t_string!(i18n, welcome.begin),
        WelcomeStep::Pushes => t_string!(i18n, welcome.end),
        _ => t_string!(i18n, welcome.use_this),
    };
    let on = step.next().map_or(Action::EndWelcome, Action::Welcome);
    // It waits for what the tap itself saves, so a request that runs must not disable it.
    let go_on = move |_| {
        // The second of two quick taps would accept the next question unseen.
        if is_same_tap(changes.last_step) {
            return;
        }
        leave_field();
        changes.want_action(on.clone());
    };
    let back = step.before().map(|before| {
        let go_back = move |_| {
            leave_field();
            changes.want_action(Action::Welcome(before));
        };
        view! { <QuietAction label=t_string!(i18n, back) on_tap=go_back /> }
    });
    let has_conflict = Memo::new(move |_| changes.has_conflict());
    on_cleanup(move || changes.leave());
    view! {
        {about}
        {fields.map(|fields| view! { <SettingsGroup>{fields}</SettingsGroup> })}
        <MainAction label disabled=has_conflict on_tap=go_on />
        {back}
    }
}
