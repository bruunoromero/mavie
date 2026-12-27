//! The two short steps from what the owner is absorbed in to the check-in. Which one is shown
//! is up to [`Screen::situation`](crate::Screen::situation).

use crate::{Answer, State, day_of, has_moved, later, skip, unanswered_slot};
use jiff::{Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// The owner said that they are on their way, or that it is to be something smaller instead.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct SetOff {
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
    at: Timestamp,
    #[serde(default)]
    tiny: Option<Tiny>,
    /// When they had set off before a Tiny Version took the place of the way there, if they had.
    #[serde(default)]
    before_tiny: Option<Timestamp>,
}

/// Says that it is a Tiny Version. Until Milestone 11 there were four to choose from, which may
/// still be stored: the aliases can go on the day after that went live.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Tiny {
    #[serde(
        alias = "treadmill_episode",
        alias = "at_home",
        alias = "walk_outside",
        alias = "at_gym"
    )]
    Suggested,
}

/// Saying the same again changes nothing, not even when it was. Whatever a skip said before, the
/// owner goes now.
pub(crate) fn set_off(state: &mut State, now: &Zoned) {
    go(state, None, now);
}

/// The same for something smaller.
pub(crate) fn shrink(state: &mut State, now: &Zoned) {
    go(state, Some(Tiny::Suggested), now);
}

fn go(state: &mut State, tiny: Option<Tiny>, now: &Zoned) {
    let today = day_of(now);
    skip::take_back(state, now);
    let before = set_off_on(state, today);
    if before.map(|it| it.tiny) != Some(tiny) {
        state.set_off = Some(SetOff {
            day: today,
            at: now.timestamp(),
            tiny,
            before_tiny: before.filter(|_| tiny.is_some()).map(|it| it.at),
        });
    }
    later::end(state, now);
}

/// Leads back to the step that something smaller took the place of, and to its nudges. After a
/// check-in there is none.
pub(crate) fn take_back_shrink(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if !is_tiny(state, today) || has_moved(state, today) {
        return;
    }
    let before = set_off_on(state, today).and_then(|it| it.before_tiny);
    state.set_off = before.map(|at| SetOff {
        day: today,
        at,
        tiny: None,
        before_tiny: None,
    });
}

/// Call it before `answer` is saved. A skip or another slot ends the way there, but not the
/// slot that the day already goes by. Both end a Later too.
pub(crate) fn answered(state: &mut State, answer: Answer, now: &Zoned) {
    let today = day_of(now);
    let standing = || unanswered_slot(state, today).map(Answer::Slot);
    if state.answers.on(today).or_else(standing) != Some(answer) || answer == Answer::Skip {
        state.set_off = None;
        state.later = None;
        state.set_aside.forget_laters();
    }
    skip::end_rest(state, today);
}

/// Whether the owner is on their way, or at a Tiny Version instead. Also while something else
/// matters more, such as a check-in.
pub(crate) fn is_at_second_step(state: &State, day: Date) -> bool {
    set_off_on(state, day).is_some()
}

/// Whether a Tiny Version took the place of the way there, also while something else matters more.
pub(crate) fn is_tiny(state: &State, day: Date) -> bool {
    set_off_on(state, day).is_some_and(|it| it.tiny.is_some())
}

/// When the owner set off on `day`, if they did.
pub(crate) fn set_off_at(state: &State, day: Date) -> Option<Timestamp> {
    Some(set_off_on(state, day)?.at)
}

fn set_off_on(state: &State, day: Date) -> Option<SetOff> {
    state.set_off.filter(|set_off| set_off.day == day)
}
