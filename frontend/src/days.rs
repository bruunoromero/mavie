//! When the owner moves: the card of the week, the list of the coming days, and the field for today
//! on the home.

use crate::{
    app::Backend,
    clock::{clock_time, now},
    components::{MainAction, SettingsAction, SettingsFooter, SettingsGroup, SettingsSection},
    i18n::*,
    pages::leave_field,
    setting_fields::{COMPACT_FIELD, Changes, DayField, FieldRow, Wish, day_with_time, objection},
};
use jiff::civil::{Date, Time};
use leptos::{html, prelude::*};
use leptos_i18n::I18nContext;
use mavie_rules::{Action, DayChange, Setting, Weekday};

/// The week, for inside a [`SettingsGroup`]: a circle for each weekday, and below them a row for
/// the one that is selected.
#[component]
pub fn WeekCard(backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let selected = RwSignal::new(Weekday::ALL[0]);
    let row_of_day = NodeRef::<html::Div>::new();
    // What can't be is said in the row of its day, and nobody could go on without an answer.
    Effect::new(move |_| {
        if let Some(Wish::Set(Setting::Weekday { weekday, .. })) = changes.in_conflict() {
            // What is typed for a day that goes counts too. Any other field stays open.
            let of_day = row_of_day.get_untracked();
            let focused = document().active_element();
            if selected.get_untracked() != weekday
                && of_day.is_some_and(|it| it.contains(focused.as_deref()))
            {
                leave_field();
            }
            selected.set(weekday);
        }
    });
    let wanted = Weekday::ALL.map(|weekday| {
        let wanted = changes.wanted(
            move |setting| match setting {
                Setting::Weekday { weekday: of, at } if of == weekday => Some(at),
                _ => None,
            },
            move |settings| settings.week.time(weekday),
        );
        Memo::new(move |_| wanted.get().flatten())
    });
    let circle = move |(weekday, time): (Weekday, Memo<Option<Time>>)| {
        let is_selected = move || selected.get() == weekday;
        let select = move |_| {
            // An iPhone leaves no field for a button, and this one goes.
            leave_field();
            changes.leave();
            selected.set(weekday);
        };
        let look = move || {
            format!(
                "grid min-h-9 min-w-9 place-items-center rounded-full border-2 px-0.5 font-medium {} {}",
                if time.get().is_some() {
                    "border-ink bg-ink text-sheet"
                } else {
                    "border-switch-off"
                },
                if is_selected() {
                    "ring-2 ring-ink ring-offset-2 ring-offset-card"
                } else {
                    ""
                },
            )
        };
        view! {
            <button
                class="pressable grid min-h-11 min-w-11 content-start justify-items-center gap-1 rounded-choice pt-1 text-small"
                aria-label=day_with_time(i18n, name_of(i18n, weekday).to_owned(), time)
                aria-pressed=move || is_selected().to_string()
                on:click=select
            >
                <span class=look>{short_of(i18n, weekday)}</span>
                // Its room stays without a time.
                <span class="min-h-lh tabular-nums">{move || time.get().map(clock_time)}</span>
            </button>
        }
    };
    let circles = Weekday::ALL.into_iter().zip(wanted).map(circle);
    let row = move || {
        let weekday = selected.get();
        let wish = move |at: Option<Time>| Wish::Set(Setting::Weekday { weekday, at });
        let on_switch = move || {
            let is_on = wanted[weekday as usize].get_untracked().is_none();
            // The screen doesn't know that one yet.
            let unsaved = untrack(|| changes.unsaved_time(weekday));
            if let Some(at) = unsaved.filter(|_| is_on) {
                changes.want(wish(Some(at)));
                return;
            }
            let screen = backend.screen;
            let settings = screen.with_untracked(|it| Some(it.as_ref()?.settings.clone()));
            if let Some(settings) = settings {
                changes.want(settings.switch_weekday(weekday, is_on));
            }
        };
        let saved = changes.saved(move |settings| settings.week.time(weekday));
        view! {
            <DayField
                name=name_of(i18n, weekday).to_owned()
                wanted=wanted[weekday as usize]
                saved=Memo::new(move |_| saved.get().flatten())
                wish=move |at| wish(Some(at))
                changes
                on_switch
                place=NodeRef::new()
            />
        }
    };
    view! {
        // As many in a row as are large enough for a finger, whatever the text size.
        <div class="grid grid-cols-[repeat(auto-fit,--spacing(11))] justify-between gap-y-1 px-3 pt-2 pb-1">
            {circles.collect_view()}
        </div>
        <div node_ref=row_of_day>{row}</div>
    }
}

/// The next seven days, each with what it will be. What the owner changes holds for that date only.
#[component]
pub fn ComingDays(backend: Backend, changes: Changes) -> impl IntoView {
    let dates = move || {
        backend.screen.with(|screen| {
            let days = screen.as_ref().map(|it| it.coming_days());
            let days = days.unwrap_or_default().iter();
            days.map(|it| it.day).collect::<Vec<_>>()
        })
    };
    view! {
        <For each=dates key=|day| *day let(day)>
            <ComingDay day backend changes />
        </For>
    }
}

/// Stays in place when changed, so that it keeps the focus.
#[component]
fn ComingDay(day: Date, backend: Backend, changes: Changes) -> impl IntoView {
    let i18n = use_i18n();
    let weekday = name_of(i18n, Weekday::of(day));
    let name = t_string!(
        i18n,
        days.date,
        name = weekday,
        day = day.day(),
        month = day.month()
    );
    let planned = changes.wanted_day(day);
    let change = move |to| changes.want(Wish::Day(day, to));
    let on_switch = move || {
        let screen = backend.screen;
        let to = planned.get_untracked().and_then(|planned| {
            screen.with_untracked(|it| Some(it.as_ref()?.switch_day(&planned, &now())))
        });
        if let Some(to) = to {
            change(to);
        }
    };
    let is_different = Memo::new(move |_| planned.get().is_some_and(|it| it.is_different()));
    let place = NodeRef::<html::Div>::new();
    let undo = move |_| {
        leave_field();
        // The button goes away under the finger, and the focus with it.
        if let Some(place) = place.get_untracked() {
            _ = place.focus();
        }
        change(DayChange::Normal);
    };
    let label = StoredValue::new(format!("{name}: {}", t_string!(i18n, days.to_normal)));
    let note = view! {
        <Show when=move || is_different.get()>
            <button
                class="pressable -mb-2 flex min-h-11 items-center text-left text-small font-medium text-tint"
                aria-label=label.get_value()
                on:click=undo
            >
                {t_string!(i18n, days.to_normal)}
            </button>
        </Show>
    };
    view! {
        <DayField
            name
            wanted=Memo::new(move |_| planned.get()?.time)
            saved=Memo::new(move |_| changes.saved_day(day)?.time)
            wish=move |at| Wish::Day(day, DayChange::At(at))
            changes
            on_switch
            note=Some(note.into_any())
            place
        />
    }
}

/// When the owner moves, on the page with the times: the week, `children` below it, and the coming
/// days. Who never said so is asked there too.
#[component]
pub fn MovementDays(backend: Backend, changes: Changes, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    let screen = backend.screen;
    let is_asked =
        Memo::new(move |_| screen.with(|it| it.as_ref().is_some_and(|it| it.asks_for_week)));
    let has_coming = Memo::new(move |_| {
        screen.with(|it| it.as_ref().is_some_and(|it| !it.coming_days().is_empty()))
    });
    let target = changes.saved(move |settings| days_a_week(i18n, settings.movement_target()));
    let intro = move || {
        let intro = if is_asked.get() {
            t_string!(i18n, days.confirm_intro)
        } else {
            t_string!(i18n, times.movement_intro)
        };
        format!("{} {intro}", target.get().unwrap_or_default())
    };
    let heading = NodeRef::<html::H2>::new();
    let confirm = move |_| {
        leave_field();
        // The button goes away under the finger, and the focus with it.
        if let Some(heading) = heading.get_untracked() {
            _ = heading.focus();
        }
        changes.want_action(Action::ConfirmWeek);
    };
    view! {
        <SettingsSection title=t_string!(i18n, times.movement) heading>
            <SettingsGroup>
                <WeekCard backend changes />
                {children()}
                <Show when=move || is_asked.get()>
                    <SettingsAction
                        label=t_string!(i18n, use_this)
                        is_tinted=true
                        disabled=Signal::derive(move || changes.has_conflict())
                        on_tap=confirm
                    />
                </Show>
            </SettingsGroup>
            <SettingsFooter text=intro />
        </SettingsSection>
        <Show when=move || has_coming.get()>
            <SettingsSection title=t_string!(i18n, days.coming)>
                <SettingsGroup>
                    <ComingDays backend changes />
                </SettingsGroup>
                <SettingsFooter text=t_string!(i18n, days.coming_intro) />
            </SettingsSection>
        </Show>
    }
}

/// Where the owner picks a time for today, on the home. It is saved by its button and not when the
/// field is left, because what Mavie suggests may be right already.
#[component]
pub fn TodaysTime(
    day: Date,
    backend: Backend,
    changes: Changes,
    /// What is in the field, if the owner changed it. It outlives this, which is built anew when a
    /// request fails.
    picked: RwSignal<Option<Time>>,
    /// Picking the time that it has already leads back, as no new situation would.
    back: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let screen = backend.screen;
    let suggested = screen.with_untracked(|screen| screen.as_ref()?.suggested_time(day, &now()));
    let wanted = move || picked.get_untracked().or(suggested);
    let shown = move || wanted().map(clock_time).unwrap_or_default();
    let field = NodeRef::<html::Input>::new();
    let place = NodeRef::<html::Div>::new();
    let refused = RwSignal::new(None);
    let reset = move || {
        // Chromium tells a field that has the focus also once the rest is gone.
        if let Some(field) = field.try_get_untracked().flatten() {
            field.set_value(&shown());
        }
    };
    let take = move |wish: Wish| {
        // A tap would be dropped, and what Mavie says must not look answered then.
        if backend.busy.get_untracked() {
            return;
        }
        let (conflict, current) = screen
            .with_untracked(|screen| {
                let conflict = wish.conflict(screen.as_ref()?);
                Some((conflict, screen.as_ref()?.time()))
            })
            .unwrap_or_default();
        picked.set(wish.time());
        reset();
        refused.set(conflict.map(|conflict| (wish, conflict)));
        if conflict.is_some() {
            return;
        }
        // Also the time that it has already: another device may have skipped today.
        backend.act(wish.action());
        if current == wish.time() {
            back.run(());
        }
    };
    let leave = move || {
        picked.set(None);
        refused.set(None);
        reset();
    };
    let explanation = move || {
        let (wish, conflict) = refused.get()?;
        Some(objection(i18n, wish, conflict, place, leave, take))
    };
    let on_input = move |event| {
        changes.set_typed(true);
        refused.set(None);
        picked.set(event_target_value(&event).parse().ok());
    };
    let on_tap = move |_| {
        if let Some(at) = wanted() {
            take(Wish::Day(day, DayChange::At(at)));
        }
    };
    view! {
        <SettingsGroup>
            <FieldRow label=t_string!(i18n, times.at) place explanation>
                <input
                    node_ref=field
                    class=COMPACT_FIELD
                    type="time"
                    aria-label=t_string!(i18n, times.at)
                    prop:value=shown()
                    on:input=on_input
                    on:blur=move |_| reset()
                />
            </FieldRow>
        </SettingsGroup>
        <MainAction label=t_string!(i18n, use_this) disabled=backend.busy on_tap />
    }
}

fn days_a_week(i18n: I18nContext<Locale>, days: u8) -> String {
    match days {
        1 => t_string!(i18n, days.one_a_week).to_owned(),
        _ => t_string!(i18n, days.a_week, days),
    }
}

pub fn short_of(i18n: I18nContext<Locale>, day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => t_string!(i18n, days.short.monday),
        Weekday::Tuesday => t_string!(i18n, days.short.tuesday),
        Weekday::Wednesday => t_string!(i18n, days.short.wednesday),
        Weekday::Thursday => t_string!(i18n, days.short.thursday),
        Weekday::Friday => t_string!(i18n, days.short.friday),
        Weekday::Saturday => t_string!(i18n, days.short.saturday),
        Weekday::Sunday => t_string!(i18n, days.short.sunday),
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
