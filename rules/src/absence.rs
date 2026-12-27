//! An Absence: two weeks without a check-in or any use of the app. Then Mavie only writes once a
//! week.

use crate::{State, day_of};
use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// How many days after the last use it begins.
const BEGINS_AFTER_DAYS: i64 = 14;

/// Those that ended, for what leaves them out.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Absences {
    /// The first day since which none is missing here.
    known_since: Option<Date>,
    /// The last use before each, and the next one after it.
    past: Vec<(Date, Date)>,
}

impl Absences {
    /// None before `today` is known, unless some already are.
    pub(crate) fn remember_from(&mut self, today: Date) {
        self.known_since.get_or_insert(today);
    }

    pub(crate) fn known_since(&self) -> Option<Date> {
        self.known_since
    }

    /// Whether one of `days` went by in one.
    pub(crate) fn touch(&self, days: &RangeInclusive<Date>) -> bool {
        let mut past = self.past.iter();
        past.any(|(last, back)| last < days.end() && back > days.start())
    }
}

/// The owner did something, or opened the app.
pub(crate) fn note_use(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let last_used = state.last_used.filter(|last| is_absence(*last, today));
    state
        .absences
        .past
        .extend(last_used.map(|last| (last, today)));
    // Travelling can bring back the day before.
    state.last_used = state.last_used.max(Some(today));
}

/// Whether `day` belongs to one if nobody uses the app until then.
pub(crate) fn is_absent(state: &State, day: Date) -> bool {
    state.last_used.is_some_and(|last| is_absence(last, day))
}

fn is_absence(last_used: Date, day: Date) -> bool {
    day >= last_used.saturating_add(BEGINS_AFTER_DAYS.days())
}
