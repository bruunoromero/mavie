//! The Conscious Skip: "not today", which is an
//! [`Answer`](crate::Answer), and Rest, which covers the answer.

use crate::{State, day_of};
use jiff::{Zoned, civil::Date};

/// Covers the owner's answer, their way there and a meeting instead of replacing them, so that
/// taking it back finds all of it again.
pub(crate) fn rest(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let before = state.resting.replace(today);
    state.rested.extend(before.filter(|day| *day != today));
}

/// Because the owner moves after all, or said something else. Days before stay days of Rest.
pub(crate) fn end_rest(state: &mut State, today: Date) {
    state.resting.take_if(|day| *day == today);
    state.rested.remove(&today);
}

/// Whichever skip it was. If there are two, both, or a repeated request would take back more.
pub(crate) fn take_back(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    end_rest(state, today);
    if state.answers.take_back_skip(today) {
        state.skip_taken_back = Some(now.datetime());
    }
}

/// Whether `day` is one of Rest, also if it is past.
pub(crate) fn is_resting(state: &State, day: Date) -> bool {
    state.resting == Some(day) || state.rested.contains(&day)
}
