//! The coming days in the settings, each of them a Home Day or an Office Day.

use crate::{
    app::Backend,
    components::{SettingsAction, SettingsGroup, SettingsSection, SettingsText},
    i18n::*,
};
use jiff::civil::{Date, Weekday};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, DayKind, PlannedDay};

/// One tap flips a day.
#[component]
pub fn Days(backend: Backend) -> impl IntoView {
    let i18n = use_i18n();
    let days = Memo::new(move |_| {
        backend.screen.with(|screen| {
            screen
                .as_ref()
                .map(|screen| screen.days.clone())
                .unwrap_or_default()
        })
    });
    let dates = move || {
        let dates = days.with(|days| days.iter().map(|it| it.day).collect::<Vec<_>>());
        dates.into_iter().enumerate()
    };

    view! {
        <Show when=move || days.with(|days| !days.is_empty())>
            <SettingsSection title=t_string!(i18n, days.title)>
                <SettingsGroup>
                    <SettingsText text=t_string!(i18n, days.intro) />
                    <For each=dates key=|it| *it let((place, day))>
                        <Day day is_today=place == 0 days backend />
                    </For>
                </SettingsGroup>
            </SettingsSection>
        </Show>
    }
}

/// It stays in place when it is flipped, so that it keeps the focus.
#[component]
fn Day(day: Date, is_today: bool, days: Memo<Vec<PlannedDay>>, backend: Backend) -> impl IntoView {
    let i18n = use_i18n();
    let name = if is_today {
        t_string!(i18n, days.today)
    } else {
        weekday(i18n, day)
    };
    let date = t!(i18n, days.date, name, day = day.day(), month = day.month());
    let kind = Memo::new(move |_| {
        days.with(|days| days.iter().find(|it| it.day == day).map(|it| it.kind))
    });
    let kind_name = move || match kind.get()? {
        DayKind::Home => Some(t_string!(i18n, days.at_home)),
        DayKind::Office => Some(t_string!(i18n, days.at_office)),
    };
    let flip = move |_| {
        if let Some(kind) = kind.get_untracked() {
            let kind = kind.other();
            backend.act(Action::SetDay { day, kind });
        }
    };

    // Each flip would take the focus from a row that is really disabled.
    let is_waiting = move || backend.busy.get().to_string();
    view! {
        <SettingsAction attr:aria-disabled=is_waiting label=date on_tap=flip>
            {kind_name}
        </SettingsAction>
    }
}

fn weekday(i18n: I18nContext<Locale>, day: Date) -> &'static str {
    match day.weekday() {
        Weekday::Monday => t_string!(i18n, days.monday),
        Weekday::Tuesday => t_string!(i18n, days.tuesday),
        Weekday::Wednesday => t_string!(i18n, days.wednesday),
        Weekday::Thursday => t_string!(i18n, days.thursday),
        Weekday::Friday => t_string!(i18n, days.friday),
        Weekday::Saturday => t_string!(i18n, days.saturday),
        Weekday::Sunday => t_string!(i18n, days.sunday),
    }
}
