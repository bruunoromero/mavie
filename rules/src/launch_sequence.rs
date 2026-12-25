//! The two short steps from what the owner is absorbed in to the check-in. Which one is shown
//! is up to [`Screen::situation`](crate::Screen::situation).

use crate::{Answer, State, TinyVersion, day_of, meeting, skip, unanswered_slot};
use jiff::{Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// The owner said that they are on their way, or chose something smaller instead.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct SetOff {
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
    at: Timestamp,
    /// What they chose instead of the way there.
    #[serde(default)]
    tiny: Option<TinyVersion>,
}

/// `tiny` is what the owner chose, if it is something smaller. Saying the same again changes
/// nothing, not even when it was. Whatever a skip said before, the owner goes now.
pub(crate) fn set_off(state: &mut State, tiny: Option<TinyVersion>, now: &Zoned) {
    let today = day_of(now);
    skip::take_back(state, now);
    if set_off_on(state, today).map(|it| it.tiny) != Some(tiny) {
        state.set_off = Some(SetOff {
            day: today,
            at: now.timestamp(),
            tiny,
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
        state.set_aside.forget_meetings();
    }
    skip::end_rest(state, today);
}

/// Whether the owner is on their way, or chose a Tiny Version instead. Also while something else
/// matters more, such as a check-in.
pub(crate) fn is_at_second_step(state: &State, day: Date) -> bool {
    set_off_on(state, day).is_some()
}

/// The Tiny Version chosen for `today`, also while something else matters more.
pub(crate) fn tiny_version(state: &State, today: Date) -> Option<TinyVersion> {
    set_off_on(state, today)?.tiny
}

/// When the owner set off on `day`, if they did.
pub(crate) fn set_off_at(state: &State, day: Date) -> Option<Timestamp> {
    Some(set_off_on(state, day)?.at)
}

fn set_off_on(state: &State, day: Date) -> Option<SetOff> {
    state.set_off.filter(|set_off| set_off.day == day)
}
