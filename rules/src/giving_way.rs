//! How the pushes about Water and Meals give way: to Movement, to a meeting, and to an owner who
//! rests or is away. Movement knows nothing of them.

use crate::{State, absence, meeting, nudges, skip};
use jiff::{SignedDuration, Timestamp, Zoned, civil::Date};

/// The least time between such a push and a Nudge for Movement.
const APART: SignedDuration = SignedDuration::from_mins(30);

/// Whether `day` gets none of them.
pub(crate) fn is_quiet(state: &State, day: Date) -> bool {
    skip::is_resting(state, day) || absence::is_absent(state, day)
}

/// `at`, or the end of the meeting that the owner is in then.
pub(crate) fn after_meeting(state: &State, at: Timestamp) -> Timestamp {
    meeting::end_at(state, at).unwrap_or(at)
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

/// The first time from `at` on, a time on `day`, that is in no meeting and far enough from every
/// Nudge for Movement.
pub(crate) fn first_free(state: &State, day: Date, at: Timestamp, now: &Zoned) -> Timestamp {
    let mut free = at;
    loop {
        let later = after_meeting(state, free);
        let later = close_nudge(state, day, later, now).map_or(later, |nudge| nudge + APART);
        if later == free {
            return free;
        }
        free = later;
    }
}
