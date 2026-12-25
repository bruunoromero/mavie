//! Which days the owner is at home, and so which ones Mavie asks for Movement.

use jiff::{
    ToSpan,
    civil::{Date, Weekday},
};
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

/// What a day is as long as the owner says nothing else about it.
fn default_kind(day: Date) -> DayKind {
    match day.weekday() {
        Weekday::Tuesday | Weekday::Friday | Weekday::Saturday | Weekday::Sunday => DayKind::Home,
        Weekday::Monday | Weekday::Wednesday | Weekday::Thursday => DayKind::Office,
    }
}

/// The days that the owner flipped, by what they said. Every other day has its default kind.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Days(BTreeMap<Date, DayKind>);

impl Days {
    /// Changes nothing for a day that the owner can't flip on `today`.
    pub(crate) fn set(&mut self, day: Date, kind: DayKind, today: Date) {
        if days_from(today).any(|it| it == day) {
            self.0.insert(day, kind);
        }
    }

    pub(crate) fn kind(&self, day: Date) -> DayKind {
        let said = self.0.get(&day).copied();
        said.unwrap_or_else(|| default_kind(day))
    }

    /// The days the owner can flip, in order.
    pub(crate) fn flippable(&self, today: Date) -> Vec<PlannedDay> {
        days_from(today)
            .map(|day| PlannedDay {
                day,
                kind: self.kind(day),
            })
            .collect()
    }
}
