//! The Vacation in the settings: a switch to start or end it, and the day back while it runs.

use crate::{
    app::Backend,
    components::{QuietAction, SettingsFooter, SettingsGroup, SettingsSection},
    i18n::*,
    setting_fields::{COMPACT_FIELD, Changes, FieldRow, SwitchRow},
};
use jiff::civil::Date;
use leptos::{html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{Action, Screen};

/// Turning it on starts a Vacation with the suggested day back and reveals the date field. While
/// one runs, another day is saved once its field is left: an iPhone's own wheel tells each step on
/// the way as a change.
#[component]
pub fn Vacation(backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let screen = backend.screen;
    let is_running = Memo::new(move |_| {
        screen.with(|screen| screen.as_ref().is_some_and(Screen::is_on_vacation))
    });
    let day_back = Memo::new(move |_| screen.with(|screen| Some(screen.as_ref()?.day_back())));
    let shown = move || day_back.get().map(|day| day.to_string());
    let limits = Memo::new(move |_| screen.with(|screen| Some(screen.as_ref()?.days_back())));
    let limit = move |of: fn(&std::ops::RangeInclusive<Date>) -> &Date| {
        move || limits.with(|limits| Some(of(limits.as_ref()?).to_string()))
    };

    let field = NodeRef::<html::Input>::new();
    let place = NodeRef::<html::Div>::new();
    let is_refused = RwSignal::new(false);
    let reset = move || {
        is_refused.set(false);
        changes.set_day_open(false);
        if let (Some(field), Some(shown)) = (field.get_untracked(), untrack(shown)) {
            field.set_value(&shown);
        }
    };
    // Also from another device, but then not over what the owner is typing.
    Effect::new(move |was_running: Option<bool>| {
        let is_running = is_running.get();
        day_back.track();
        if was_running != Some(is_running) || !changes.is_day_open() {
            reset();
        }
        is_running
    });
    on_cleanup(move || changes.set_day_open(false));

    // An iPhone may offer any day, whatever the limits of the field say. One that can't be stays
    // there until the owner fixes it or leaves it as it is.
    let chosen = move || {
        let day: Option<Date> = field.get_untracked()?.value().parse().ok();
        let limits = limits.try_get_untracked().flatten()?;
        let chosen = day.filter(|day| limits.contains(day));
        is_refused.set(chosen.is_none());
        chosen
    };
    let leave = move |_| {
        // Pages leave their field before they go (`leave_field`), but Chromium may tell it again.
        let Some(before) = day_back.try_get_untracked().flatten() else {
            return;
        };
        match chosen() {
            Some(back) if back == before => changes.set_day_open(false),
            Some(back) if is_running.try_get_untracked() == Some(true) => {
                changes.set_day_open(false);
                changes.want_action(Action::GoOnVacation { back });
            }
            _ => {}
        }
    };
    let on_input = move |_| {
        changes.set_day_open(true);
        is_refused.set(false);
    };
    let on_toggle = move |_| {
        if backend.busy.get_untracked() {
            return;
        }
        if is_running.get_untracked() {
            reset();
            changes.want_action(Action::EndVacation);
        } else if let Some(back) = day_back.get_untracked() {
            changes.want_action(Action::GoOnVacation { back });
        }
    };

    let explanation = move || {
        let keep = move |_| {
            // The button goes away under the finger, and the focus with it.
            if let Some(place) = place.get_untracked() {
                _ = place.focus();
            }
            reset();
        };
        is_refused.get().then(|| {
            view! {
                <p class="pt-1 text-pretty">{t_string!(i18n, vacation.cannot_be)}</p>
                <div class="mt-2 grid pb-1.5">
                    <QuietAction label=t_string!(i18n, conflict.leave) on_tap=keep />
                </div>
            }
            .into_any()
        })
    };
    let intro = move || {
        if is_running.get() {
            t_string!(i18n, vacation.running_intro)
        } else {
            t_string!(i18n, vacation.intro)
        }
    };
    // A tap would take the focus from a switch that is really disabled.
    let is_waiting = Signal::derive(move || backend.busy.get());
    let label = t_string!(i18n, vacation.back);
    view! {
        <SettingsSection title=t_string!(i18n, vacation.settings)>
            <SettingsGroup>
                <SwitchRow
                    label=t_string!(i18n, vacation.toggle)
                    is_on=is_running
                    disabled=is_waiting
                    on_toggle
                />
                <Show when=move || is_running.get()>
                    <FieldRow label place explanation>
                        <input
                            node_ref=field
                            class=COMPACT_FIELD
                            type="date"
                            aria-label=label
                            min=limit(|days| days.start())
                            max=limit(|days| days.end())
                            prop:value=untrack(shown)
                            on:input=on_input
                            on:blur=leave
                        />
                    </FieldRow>
                </Show>
            </SettingsGroup>
            <SettingsFooter text=intro />
        </SettingsSection>
    }
}

/// Such as "5 de janeiro".
pub fn day_in_words(i18n: I18nContext<Locale>, day: Date) -> String {
    let month = match day.month() {
        ..=1 => t_string!(i18n, vacation.months.january),
        2 => t_string!(i18n, vacation.months.february),
        3 => t_string!(i18n, vacation.months.march),
        4 => t_string!(i18n, vacation.months.april),
        5 => t_string!(i18n, vacation.months.may),
        6 => t_string!(i18n, vacation.months.june),
        7 => t_string!(i18n, vacation.months.july),
        8 => t_string!(i18n, vacation.months.august),
        9 => t_string!(i18n, vacation.months.september),
        10 => t_string!(i18n, vacation.months.october),
        11 => t_string!(i18n, vacation.months.november),
        12.. => t_string!(i18n, vacation.months.december),
    };
    let day = match day.day() {
        1 => t_string!(i18n, vacation.first).to_owned(),
        day => day.to_string(),
    };
    t_string!(i18n, vacation.day, day, month)
}
