use crate::{
    app::Backend,
    components::{SettingsAction, SettingsGroup, SettingsRow, SettingsSection, SettingsText},
    i18n::*,
};
use jiff::civil::Date;
use leptos::prelude::*;
use mavie_rules::Action;

/// Starts and stops the week of test pushes. Stopping must work even when notifications
/// don't.
#[component]
pub fn TestWeek(
    /// The day the running test ends, if one runs.
    #[prop(into)]
    ends: Signal<Option<Date>>,
    #[prop(into)] can_start: Signal<bool>,
    backend: Backend,
) -> impl IntoView {
    let i18n = use_i18n();
    let busy = backend.busy;
    let rows = move || match ends.get() {
        Some(ends) => view! {
            <SettingsRow label=t_string!(
                i18n, test_week.running
            )>{t!(i18n, test_week.until, day = ends.day(), month = ends.month())}</SettingsRow>
            <SettingsAction
                label=t_string!(i18n, test_week.stop)
                disabled=busy
                on_tap=move |_| backend.act(Action::StopTestWeek)
            />
        }
        .into_any(),
        None => view! {
            <SettingsText text=t_string!(i18n, test_week.intro) />
            <SettingsAction
                label=t_string!(i18n, test_week.start)
                disabled=busy
                on_tap=move |_| backend.act(Action::StartTestWeek)
            />
        }
        .into_any(),
    };

    view! {
        <Show when=move || ends.get().is_some() || can_start.get()>
            <SettingsSection title=t_string!(i18n, test_week.title)>
                <SettingsGroup>{rows}</SettingsGroup>
            </SettingsSection>
        </Show>
    }
}
