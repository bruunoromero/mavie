//! How the pushes about Water and Meals give way: to Movement, to a Later, and to an owner who
//! rests, is on Vacation or doesn't use the app. Movement knows nothing of them.

use crate::{State, absence, later, launch_sequence, nudges, skip, vacation};
use jiff::{SignedDuration, Timestamp, Zoned, civil::Date};

/// The least time between such a push and a Nudge for Movement.
const APART: SignedDuration = SignedDuration::from_mins(30);

/// Whether `day` gets none of them.
pub(crate) fn gets_none(state: &State, day: Date) -> bool {
    skip::is_resting(state, day) || vacation::is_away(state, day) || absence::is_absent(state, day)
}

/// `at`, or the end of the Later that runs then.
pub(crate) fn after_later(state: &State, at: Timestamp) -> Timestamp {
    later::end_at(state, at).unwrap_or(at)
}

/// The last Nudge for Movement that `at`, a time on `day`, is too close to: one that went out, or
/// that is still to come.
pub(crate) fn close_nudge(
    state: &State,
    day: Date,
    at: Timestamp,
    now: &Zoned,
) -> Option<Timestamp> {
    let nudges = nudges::times_around(state, day, now).into_iter();
    nudges
        .filter(|nudge| nudge.duration_since(at).abs() < APART)
        .max()
}

/// Whether `at`, a time on `day`, belongs to Movement: a Nudge for it is close, the owner is just
/// setting off, or the Launch Sequence is under way. One that merely stands on the home, long
/// after its last Nudge, is not.
pub(crate) fn is_for_movement(state: &State, day: Date, at: Timestamp, now: &Zoned) -> bool {
    let sets_off = launch_sequence::set_off_at(state, day)
        .is_some_and(|set_off| at.duration_since(set_off).abs() < APART);
    let is_under_way = nudges::calls_for_slot(state, day, now.time_zone())
        .is_some_and(|(first, last)| first <= at && at < last + APART);
    sets_off || is_under_way || close_nudge(state, day, at, now).is_some()
}

/// The first time from `at` on, a time on `day`, that is in no Later and far enough from every
/// Nudge for Movement.
pub(crate) fn first_free(state: &State, day: Date, at: Timestamp, now: &Zoned) -> Timestamp {
    let mut free = at;
    loop {
        let later = after_later(state, free);
        let later = close_nudge(state, day, later, now).map_or(later, |nudge| nudge + APART);
        if later == free {
            return free;
        }
        free = later;
    }
}

/// The same for a day on which nothing but these Nudges comes in between, in minutes.
pub(crate) fn free_from(at: i64, nudges: [i64; nudges::SERIES]) -> i64 {
    let close = |at: i64| {
        let nudges = nudges.into_iter();
        nudges.filter(|it| (it - at).abs() < APART.as_mins()).max()
    };
    close(at).map_or(at, |nudge| free_from(nudge + APART.as_mins(), nudges))
}
