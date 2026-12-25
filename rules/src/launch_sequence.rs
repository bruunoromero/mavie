//! The two short steps from what the owner is absorbed in to the check-in. Which one is shown
//! is up to [`Screen::situation`](crate::Screen::situation). Also the way out of both for whoever
//! isn't feeling well.

use crate::{Answer, State, day_of, meeting, unanswered_slot};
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
    take_back_skip(state, today);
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
    state.not_well = None;
}

/// A Conscious Skip that covers the owner's answer and their way there instead of replacing
/// them, so that taking it back finds both again.
pub(crate) fn not_well(state: &mut State, now: &Zoned) {
    state.not_well = Some(day_of(now));
}

/// Whichever skip it was. If there are two, both, or a repeated request would take back more.
pub(crate) fn take_back_skip(state: &mut State, today: Date) {
    state.not_well = None;
    state.answers.take_back_skip(today);
}

pub(crate) fn is_not_well(state: &State, today: Date) -> bool {
    state.not_well == Some(today)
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
