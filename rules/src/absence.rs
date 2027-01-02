//! An Absence: two weeks without a check-in or any use of the app. Then Mavie only writes once a
//! week. A Vacation is none, and the two weeks begin anew with its day back.

use crate::{State, day_of, vacation};
use jiff::{ToSpan, Zoned, civil::Date};

/// How many days after the last use, or the last day back from a Vacation, it begins.
const BEGINS_AFTER_DAYS: i64 = 14;

/// The owner did something, or opened the app.
pub(crate) fn note_use(state: &mut State, now: &Zoned) {
    // Travelling can bring back the day before.
    state.last_used = state.last_used.max(Some(day_of(now)));
}

/// Whether `day` belongs to one if nobody uses the app until then.
pub(crate) fn is_absent(state: &State, day: Date) -> bool {
    counted_from(state).is_some_and(|from| day >= from.saturating_add(BEGINS_AFTER_DAYS.days()))
}

/// The last use, or the day back from the last Vacation if that is later. In a Vacation it is still
/// ahead.
fn counted_from(state: &State) -> Option<Date> {
    state.last_used.max(vacation::last_back(state))
}
