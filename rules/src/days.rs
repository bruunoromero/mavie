//! Which days the owner is at home, and so which ones Mavie asks for Movement.

use crate::{State, day_of};
use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many days the owner sees, and can flip, from today on.
const DAYS_AHEAD: i64 = 7;

/// Whether the app asks for Movement on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayKind {
    Home,
    Office,
}

impl DayKind {
    /// What flipping makes of it.
    pub fn other(self) -> Self {
        match self {
            Self::Home => Self::Office,
            Self::Office => Self::Home,
        }
    }
}

/// One of the days that the owner can flip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedDay {
    pub day: Date,
    pub kind: DayKind,
}

fn days_from(today: Date) -> impl Iterator<Item = Date> {
    (0..DAYS_AHEAD).map(move |days| today.saturating_add(days.days()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    pub fn of(day: Date) -> Self {
        Self::ALL[day.weekday().to_monday_zero_offset() as usize]
    }
}

/// What each day of a week is as long as the owner says nothing else about one: from Monday on,
/// whether it is a Home Day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HomeWeekdays([bool; 7]);

impl Default for HomeWeekdays {
    fn default() -> Self {
        Self([false, true, false, false, true, true, true])
    }
}

impl HomeWeekdays {
    pub(crate) const EVERY_DAY: Self = Self([true; 7]);

    pub fn kind(&self, weekday: Weekday) -> DayKind {
        if self.0[weekday as usize] {
            DayKind::Home
        } else {
            DayKind::Office
        }
    }

    pub(crate) fn set(&mut self, weekday: Weekday, kind: DayKind) {
        self.0[weekday as usize] = kind == DayKind::Home;
    }

    /// Whether every week has a Home Day.
    pub(crate) fn has_any(&self) -> bool {
        self.0.contains(&true)
    }
}

/// The days that the owner flipped, by what they said. Every other day is what its weekday is.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Days(BTreeMap<Date, DayKind>);

/// What the weekdays were before the owner changed them, by the day from which they no longer
/// were. So the past stays as it was.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct HomeWeekdaysBefore(BTreeMap<Date, HomeWeekdays>);

pub(crate) fn kind(state: &State, day: Date) -> DayKind {
    if let Some(said) = state.days.0.get(&day) {
        return *said;
    }
    let mut changed_later = state.home_weekdays_before.0.iter().filter(|it| *it.0 > day);
    let weekdays = changed_later
        .next()
        .map_or(state.settings.home_weekdays, |(_, before)| *before);
    weekdays.kind(Weekday::of(day))
}

/// Flips one day. Changes nothing for one that the owner can't flip today.
pub(crate) fn set(state: &mut State, day: Date, kind: DayKind, now: &Zoned) {
    changing_today(state, now, |state| {
        if days_from(day_of(now)).any(|it| it == day) {
            state.days.0.insert(day, kind);
        }
    });
}

/// Changes what the weekdays are from today on.
pub(crate) fn change_weekdays(state: &mut State, new: HomeWeekdays, now: &Zoned) {
    changing_today(state, now, |state| {
        let was = std::mem::replace(&mut state.settings.home_weekdays, new);
        // There are later ones only for an owner who travelled back to the day before.
        let since = state.home_weekdays_before.0.split_off(&day_of(now));
        let before = since.into_values().next().unwrap_or(was);
        state.home_weekdays_before.0.insert(day_of(now), before);
    });
}

/// Remembers when today became a Home Day, if `change` makes it one.
fn changing_today(state: &mut State, now: &Zoned, change: impl FnOnce(&mut State)) {
    let today = day_of(now);
    let was = kind(state, today);
    change(state);
    if (was, kind(state, today)) == (DayKind::Office, DayKind::Home) {
        state.home_since = Some(now.datetime());
    }
}

/// The days the owner can flip, in order.
pub(crate) fn flippable(state: &State, today: Date) -> Vec<PlannedDay> {
    let planned = days_from(today).map(|day| PlannedDay {
        day,
        kind: kind(state, day),
    });
    planned.collect()
}
