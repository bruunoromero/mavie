//! The coming days in the settings, each of them a Home Day or an Office Day.

use crate::{
    app::Backend,
    components::{SettingsFooter, SettingsGroup, SettingsSection},
    i18n::*,
    setting_fields::{Changes, POPUP_SELECT, PopUpChevron},
};
use jiff::civil::Date;
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{Action, DayKind, PlannedDay, Setting, Weekday};

/// Lets the owner change whether each coming day is a Home Day or an Office Day.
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
                    <For each=dates key=|it| *it let((place, day))>
                        <Day day is_today=place == 0 days backend />
                    </For>
                </SettingsGroup>
                <SettingsFooter text=t_string!(i18n, days.intro) />
            </SettingsSection>
        </Show>
    }
}

/// Stays in place when changed, so that it keeps the focus.
#[component]
fn Day(day: Date, is_today: bool, days: Memo<Vec<PlannedDay>>, backend: Backend) -> impl IntoView {
    let i18n = use_i18n();
    let name = if is_today {
        t_string!(i18n, days.today)
    } else {
        name_of(i18n, Weekday::of(day))
    };
    let date = t_string!(i18n, days.date, name, day = day.day(), month = day.month());
    let kind = Memo::new(move |_| {
        days.with(|days| days.iter().find(|it| it.day == day).map(|it| it.kind))
    });
    let pick = move |event| {
        let chosen = match event_target_value(&event).as_str() {
            "home" => DayKind::Home,
            "office" => DayKind::Office,
            _ => return,
        };
        if kind.get_untracked() != Some(chosen) {
            backend.act(Action::SetDay { day, kind: chosen });
        }
    };

    // Each change would take the focus from a field that is really disabled.
    let is_waiting = move || backend.busy.get().to_string();
    view! {
        <div class="px-4 py-1.5">
            <label class="flex min-h-11 flex-wrap items-center justify-between gap-x-3 gap-y-1">
                <span class="font-medium wrap-anywhere">{date.clone()}</span>
                <span class="relative inline-flex items-center">
                    <select
                        class=POPUP_SELECT
                        aria-label=date
                        aria-disabled=is_waiting
                        on:change=pick
                    >
                        <option
                            value="home"
                            prop:selected=move || kind.get() == Some(DayKind::Home)
                        >
                            {t_string!(i18n, days.at_home)}
                        </option>
                        <option
                            value="office"
                            prop:selected=move || kind.get() == Some(DayKind::Office)
                        >
                            {t_string!(i18n, days.at_office)}
                        </option>
                    </select>
                    <PopUpChevron />
                </span>
            </label>
        </div>
    }
}

/// Which weekdays are Home Days, unless the owner changes one of the days below. One tap changes
/// one.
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
                "grid min-h-10 min-w-10 place-items-center rounded-full border-2 border-ink bg-ink px-1.5 text-small text-sheet"
            } else {
                "grid min-h-10 min-w-10 place-items-center rounded-full border-2 border-line px-1.5 text-small"
            }
        };
        // Each tap would take the focus from a button that is really disabled.
        let is_waiting = move || backend.busy.get().to_string();
        view! {
            <button
                class="pressable grid min-h-11 min-w-11 place-items-center font-medium"
                aria-label=name_of(i18n, weekday)
                aria-pressed=move || is_home.get().to_string()
                aria-disabled=is_waiting
                on:click=change
            >
                <span class=look>{short_of(i18n, weekday)}</span>
            </button>
        }
    };
    view! {
        <SettingsSection title=t_string!(i18n, weekdays.title)>
            <SettingsGroup>
                // As many in a row as are large enough for a finger, whatever the text size.
                <div class="grid grid-cols-[repeat(auto-fit,--spacing(11))] justify-between gap-y-1 px-2.5 py-2">
                    {Weekday::ALL.map(day).collect_view()}
                </div>
            </SettingsGroup>
            <SettingsFooter text=t_string!(i18n, weekdays.intro) />
        </SettingsSection>
    }
}

fn short_of(i18n: I18nContext<Locale>, day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => t_string!(i18n, weekdays.short.monday),
        Weekday::Tuesday => t_string!(i18n, weekdays.short.tuesday),
        Weekday::Wednesday => t_string!(i18n, weekdays.short.wednesday),
        Weekday::Thursday => t_string!(i18n, weekdays.short.thursday),
        Weekday::Friday => t_string!(i18n, weekdays.short.friday),
        Weekday::Saturday => t_string!(i18n, weekdays.short.saturday),
        Weekday::Sunday => t_string!(i18n, weekdays.short.sunday),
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
