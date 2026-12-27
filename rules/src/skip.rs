//! The Conscious Skip: "not today", which is an [`Answer`](crate::Answer).

use crate::{State, day_of};
use jiff::Zoned;

/// It changes nothing if today has none, or if the owner has said since when they will move.
pub(crate) fn take_back(state: &mut State, now: &Zoned) {
    if state.answers.take_back_skip(day_of(now)) {
        state.skip_taken_back = Some(now.datetime());
        // On the day that Milestone 12 came, today can be one (`stored_names.rs`).
        state.passed_over.remove(&day_of(now));
    }
}
