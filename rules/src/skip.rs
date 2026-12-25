//! The Conscious Skip: "not today", which is an
//! [`Answer`](crate::Answer), and Rest, which covers the answer.

use crate::{State, day_of};
use jiff::{Zoned, civil::Date};

/// Covers the owner's answer, their way there and a meeting instead of replacing them, so that
/// taking it back finds all of it again.
pub(crate) fn rest(state: &mut State, now: &Zoned) {
    state.resting = Some(day_of(now));
}

/// Whichever skip it was. If there are two, both, or a repeated request would take back more.
pub(crate) fn take_back(state: &mut State, now: &Zoned) {
    state.resting = None;
    if state.answers.take_back_skip(day_of(now)) {
        state.skip_taken_back = Some(now.datetime());
    }
}

pub(crate) fn is_resting(state: &State, today: Date) -> bool {
    state.resting == Some(today)
}
