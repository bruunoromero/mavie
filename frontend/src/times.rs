//! When Mavie may say what, on a page of its own, and the rows in the settings that show it and
//! lead there. Beside them are the targets.

use crate::{
    components::{SettingsFooter, SettingsGroup, SettingsNav, SettingsSection},
    i18n::*,
    pages::Pages,
    setting_fields::{Changes, NumberField, PickField, TimeField},
    slots::clock_time,
};
use leptos::prelude::*;
use leptos_i18n::I18nContext;
use mavie_rules::{MovementSlot, Setting, Settings, WaterTime};

/// The page, with the slots first.
#[component]
pub fn Times(changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let pages = expect_context::<Pages>();
    Effect::new(move |_| {
        let Some(section) = pages.times_section().get() else {
            return;
        };
        pages.times_section().update_untracked(|slot| *slot = None);
        if section == "movement" {
            return;
        }
        let id = format!("times-{section}");
        request_animation_frame(move || {
            if let Some(el) = document().get_element_by_id(&id) {
                el.scroll_into_view();
            }
        });
    });
    let water = move |label, which| {
        let saved = changes.saved(move |settings| settings.water_times.of(which));
        let setting = move |at| Setting::WaterTime { which, at };
        view! { <TimeField label changes saved setting /> }
    };
    let first_nudges = Settings::first_nudges()
        .map(|minutes| (minutes, t_string!(i18n, times.minutes_before, minutes)));
    on_cleanup(move || changes.leave());

    view! {
        <div class="grid shrink-0 grid-cols-1 gap-3">
            <div id="times-movement" class="scroll-mt-2">
                <SettingsSection title=t_string!(i18n, times.movement)>
                    <SettingsGroup>
                        <SlotFields changes />
                        <PickField
                            label=t_string!(i18n, times.first_nudge)
                            changes
                            saved=changes.saved(|settings| settings.first_nudge)
                            choices=first_nudges.into()
                            setting=Setting::FirstNudge
                        />
                    </SettingsGroup>
                    <SettingsFooter text=t_string!(i18n, times.movement_intro) />
                </SettingsSection>
            </div>
            <div id="times-silence" class="scroll-mt-2">
                <SettingsSection title=t_string!(i18n, times.silence)>
                    <SettingsGroup>
                        <SilenceFields changes />
                    </SettingsGroup>
                    <SettingsFooter text=t_string!(i18n, times.silence_intro) />
                </SettingsSection>
            </div>
            <div id="times-water" class="scroll-mt-2">
                <SettingsSection title=t_string!(i18n, times.water)>
                    <SettingsGroup>
                        {water(t_string!(i18n, times.first), WaterTime::Midday)}
                        {water(t_string!(i18n, times.second), WaterTime::Afternoon)}
                        {water(t_string!(i18n, times.third), WaterTime::Evening)}
                    </SettingsGroup>
                    <SettingsFooter text=t_string!(i18n, times.water_intro) />
                </SettingsSection>
            </div>
            <div id="times-meals" class="scroll-mt-2">
                <SettingsSection title=t_string!(i18n, times.meals)>
                    <SettingsGroup>
                        <TimeField
                            label=t_string!(i18n, times.meals_at)
                            changes
                            saved=changes.saved(|settings| settings.meals_at)
                            setting=Setting::MealsAt
                        />
                    </SettingsGroup>
                </SettingsSection>
            </div>
        </div>
    }
}

/// What the times are, each row leading to their page, and the targets, which change right here.
#[component]
pub fn TimesAndTargets(changes: Changes, pages: Pages) -> impl IntoView {
    let i18n = use_i18n();
    let row = move |label, section, value: Memo<Option<String>>| {
        view! {
            <SettingsNav label on_tap=move |_| pages.open_times_at(section)>
                {value}
            </SettingsNav>
        }
    };
    let slots = changes.saved(|settings| {
        let starts = MovementSlot::ALL.map(|slot| clock_time(settings.slot_times.of(slot)));
        starts.join(", ")
    });
    let silence = changes.saved(move |settings| {
        let (from, until) = (settings.silence.from, settings.silence.until);
        let (from, until) = (clock_time(from), clock_time(until));
        t_string!(i18n, times.from_until, from, until)
    });
    let water = changes.saved(|settings| {
        let times = WaterTime::ALL.map(|which| clock_time(settings.water_times.of(which)));
        times.join(", ")
    });
    let meals = changes.saved(|settings| clock_time(settings.meals_at));
    let movement_targets = Settings::movement_targets().map(move |days| match days {
        1 => (days, t_string!(i18n, targets.one_day).to_owned()),
        _ => (days, t_string!(i18n, targets.days, days)),
    });
    let total = changes.saved(move |settings| {
        let litres = litres(i18n, settings.water_target_ml());
        match settings.water_target {
            1 => t_string!(i18n, targets.water_total_one, litres),
            bottles => t_string!(i18n, targets.water_total, bottles, litres),
        }
    });
    on_cleanup(move || changes.leave());

    view! {
        <SettingsSection title=t_string!(i18n, times.and_targets)>
            <SettingsGroup>
                {row(t_string!(i18n, times.movement), "movement", slots)}
                {row(t_string!(i18n, times.silence), "silence", silence)}
                {row(t_string!(i18n, times.water), "water", water)}
                {row(t_string!(i18n, times.meals), "meals", meals)}
            </SettingsGroup>
            <SettingsGroup>
                <PickField
                    label=t_string!(i18n, targets.movement)
                    changes
                    saved=changes.saved(Settings::movement_target)
                    choices=movement_targets.collect()
                    setting=Setting::MovementTarget
                />
                <WaterTargetFields changes />
            </SettingsGroup>
            <SettingsFooter text=total />
        </SettingsSection>
    }
}

/// When the slots start, for inside a [`SettingsGroup`].
#[component]
pub fn SlotFields(changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let slot = move |label, slot| {
        let saved = changes.saved(move |settings| settings.slot_times.of(slot));
        let setting = move |at| Setting::SlotTime { slot, at };
        view! { <TimeField label changes saved setting /> }
    };
    view! {
        {slot(t_string!(i18n, times.before_work), MovementSlot::BeforeWork)}
        {slot(t_string!(i18n, times.lunch), MovementSlot::Lunch)}
        {slot(t_string!(i18n, times.after_work), MovementSlot::AfterWork)}
    }
}

/// The silent hours, for inside a [`SettingsGroup`].
#[component]
pub fn SilenceFields(changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <TimeField
            label=t_string!(i18n, times.from)
            changes
            saved=changes.saved(|settings| settings.silence.from)
            setting=Setting::SilentFrom
        />
        <TimeField
            label=t_string!(i18n, times.until)
            changes
            saved=changes.saved(|settings| settings.silence.until)
            setting=Setting::SilentUntil
        />
    }
}

/// How many bottles a day, and how large one is, for inside a [`SettingsGroup`].
#[component]
pub fn WaterTargetFields(changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let water_targets = Settings::water_targets().map(move |bottles| match bottles {
        1 => (bottles, t_string!(i18n, targets.one_bottle).to_owned()),
        _ => (bottles, t_string!(i18n, targets.bottles, bottles)),
    });
    view! {
        <PickField
            label=t_string!(i18n, targets.water)
            changes
            saved=changes.saved(|settings| settings.water_target)
            choices=water_targets.collect()
            setting=Setting::WaterTarget
        />
        <NumberField
            label=t_string!(i18n, targets.bottle_size)
            unit=t_string!(i18n, targets.ml)
            changes
            saved=changes.saved(|settings| settings.bottle_ml)
            setting=Setting::BottleMl
        />
    }
}

/// Rounded to a tenth, with the comma and the singular that Portuguese has below two.
fn litres(i18n: I18nContext<Locale>, ml: u32) -> String {
    let tenths = (ml + 50) / 100;
    let amount = match tenths % 10 {
        0 => (tenths / 10).to_string(),
        tenth => format!("{},{tenth}", tenths / 10),
    };
    if tenths < 20 {
        t_string!(i18n, targets.litre, amount)
    } else {
        t_string!(i18n, targets.litres, amount)
    }
}
