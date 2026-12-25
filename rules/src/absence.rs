//! An Absence: two weeks without a check-in or any use of the app. Then Mavie only writes once a
//! week.

use crate::{State, day_of};
use jiff::{ToSpan, Zoned, civil::Date};

/// How many days after the last use it begins.
const BEGINS_AFTER_DAYS: i64 = 14;

/// The owner did something, or opened the app.
pub(crate) fn note_use(state: &mut State, now: &Zoned) {
    // Travelling can bring back the day before.
    state.last_used = state.last_used.max(Some(day_of(now)));
}

/// Whether `day` belongs to one if nobody uses the app until then.
pub(crate) fn is_absent(state: &State, day: Date) -> bool {
    state
        .last_used
        .is_some_and(|last| day >= last.saturating_add(BEGINS_AFTER_DAYS.days()))
}
