//! The two short steps from what the owner is absorbed in to the check-in. Which one is shown
//! is up to [`Screen::situation`](crate::Screen::situation).

use crate::{Answer, State, day_of, meeting, skip, unanswered_slot};
use jiff::{Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// The owner said that they are on their way.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct SetOff {
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
    at: Timestamp,
}

/// Saying it again changes nothing, not even when it was. Whatever a skip said before, the
/// owner goes now.
pub(crate) fn set_off(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    skip::take_back(state, now);
    if !is_on_the_way(state, today) {
        state.set_off = Some(SetOff {
            day: today,
            at: now.timestamp(),
        });
    }
    meeting::end(state, now);
}

/// Call it before `answer` is saved. A skip or another slot ends the way there, but not the
/// slot that the day already goes by. Both end a meeting too.
pub(crate) fn answered(state: &mut State, answer: Answer, now: &Zoned) {
    let today = day_of(now);
    let standing = || unanswered_slot(state, today).map(Answer::Slot);
    if state.answers.on(today).or_else(standing) != Some(answer) || answer == Answer::Skip {
        state.set_off = None;
        state.meeting = None;
    }
    state.resting = None;
}

/// Also while something else matters more, such as a check-in.
pub(crate) fn is_on_the_way(state: &State, today: Date) -> bool {
    set_off_at(state, today).is_some()
}

/// When the owner set off on `day`, if they did.
pub(crate) fn set_off_at(state: &State, day: Date) -> Option<Timestamp> {
    let set_off = state.set_off.filter(|set_off| set_off.day == day)?;
    Some(set_off.at)
}
