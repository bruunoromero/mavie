//! The Target Review: once, after four full weeks, Mavie may propose a lower target for Movement.
//! Nothing the owner sees tells what it goes by.

use crate::{Proposal, State, days_moved, vacation};
use jiff::{ToSpan, civil::Date};
use std::ops::RangeInclusive;

/// How many weeks it goes by.
const WEEKS: usize = 4;
/// On how many days it stands at most. After them it is as if the owner had kept their target.
const MOST_DAYS: u8 = 3;

/// It goes by the first weeks that count, which stay the same, so it is decided only once.
pub(crate) fn due(state: &State, today: Date) -> Option<Proposal> {
    if state.settings.has_own_movement_target() || state.days_proposing_two >= MOST_DAYS {
        return None;
    }
    let target = usize::from(state.settings.movement_target());
    let reviewed: Vec<_> = full_weeks(state, today)
        .filter(|week| counts(state, week))
        .take(WEEKS)
        .collect();
    let met = reviewed
        .iter()
        .filter(|week| days_moved(state, *week.start()) >= target);
    (reviewed.len() == WEEKS && met.count() * 2 < WEEKS).then_some(Proposal::TwoDays)
}

/// Those that are over, from the first of which everything is known, Monday to Sunday.
fn full_weeks(state: &State, today: Date) -> impl Iterator<Item = RangeInclusive<Date>> {
    let first = state.absences.known_since();
    let mondays = first.into_iter().flat_map(|first| {
        let since_monday = i64::from(first.weekday().to_monday_zero_offset());
        let monday = first.saturating_add(((7 - since_monday) % 7).days());
        monday.series(7.days())
    });
    mondays
        .map(|monday| monday..=monday.saturating_add(6.days()))
        .take_while(move |week| *week.end() < today)
}

/// Whether the owner could go by their target in that week: neither a day to pass
/// over, nor a Vacation, nor an Absence is in it.
fn counts(state: &State, week: &RangeInclusive<Date>) -> bool {
    let mut days = week.start().series(1.day()).take(7);
    !days.any(|day| state.passed_over.contains(&day))
        && !vacation::touches(state, week)
        && !state.absences.touch(week)
}
