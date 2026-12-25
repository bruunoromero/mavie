//! The coming days in the settings, each of them a Home Day or an Office Day.

use crate::{
    app::Backend,
    components::{SettingsAction, SettingsGroup, SettingsSection, SettingsText},
    i18n::*,
    setting_fields::Changes,
};
use jiff::civil::Date;
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, DayKind, PlannedDay, Setting, Weekday};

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
        name_of(i18n, Weekday::of(day))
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

/// Which weekdays are Home Days, unless the owner flips one of the days below. One tap changes one.
#[component]
pub fn HomeWeekdaysSetting(backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let saved = changes.saved(|settings| settings.home_weekdays);
    let day = move |weekday: Weekday| {
        let is_home = Memo::new(move |_| {
            let kind = saved.get().map(|weekdays| weekdays.kind(weekday));
            kind == Some(DayKind::Home)
        });
        let change = move |_| {
            if let Some(weekdays) = saved.get_untracked() {
                let kind = weekdays.kind(weekday).other();
                changes.want(Setting::Weekday { weekday, kind });
            }
        };
        let look = move || {
            if is_home.get() {
                "grid size-10 place-items-center rounded-full border-2 border-ink bg-ink text-sheet"
            } else {
                "grid size-10 place-items-center rounded-full border-2 border-line"
            }
        };
        // Each tap would take the focus from a button that is really disabled.
        let is_waiting = move || backend.busy.get().to_string();
        view! {
            <button
                class="pressable grid min-h-11 place-items-center font-medium"
                aria-label=name_of(i18n, weekday)
                aria-pressed=move || is_home.get().to_string()
                aria-disabled=is_waiting
                on:click=change
            >
                <span class=look>{initial_of(i18n, weekday)}</span>
            </button>
        }
    };
    view! {
        <SettingsSection title=t_string!(i18n, weekdays.title)>
            <SettingsGroup>
                <div class="pb-2.5">
                    <SettingsText text=t_string!(i18n, weekdays.intro) />
                    // As many in a row as are large enough for a finger, whatever the text size.
                    // The outer circles line up with the text.
                    <div class="-mx-0.75 grid grid-cols-[repeat(auto-fit,--spacing(11))] justify-between">
                        {Weekday::ALL.map(day).collect_view()}
                    </div>
                </div>
            </SettingsGroup>
        </SettingsSection>
    }
}

fn initial_of(i18n: I18nContext<Locale>, day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => t_string!(i18n, weekdays.initial.monday),
        Weekday::Tuesday => t_string!(i18n, weekdays.initial.tuesday),
        Weekday::Wednesday => t_string!(i18n, weekdays.initial.wednesday),
        Weekday::Thursday => t_string!(i18n, weekdays.initial.thursday),
        Weekday::Friday => t_string!(i18n, weekdays.initial.friday),
        Weekday::Saturday => t_string!(i18n, weekdays.initial.saturday),
        Weekday::Sunday => t_string!(i18n, weekdays.initial.sunday),
    }
}

fn name_of(i18n: I18nContext<Locale>, day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => t_string!(i18n, days.monday),
        Weekday::Tuesday => t_string!(i18n, days.tuesday),
        Weekday::Wednesday => t_string!(i18n, days.wednesday),
        Weekday::Thursday => t_string!(i18n, days.thursday),
        Weekday::Friday => t_string!(i18n, days.friday),
        Weekday::Saturday => t_string!(i18n, days.saturday),
        Weekday::Sunday => t_string!(i18n, days.sunday),
    }
}
