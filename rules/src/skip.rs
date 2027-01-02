//! The Conscious Skip: "not today". It stays a Movement Day.

use crate::{State, day_of};
use jiff::Zoned;

pub(crate) fn skip(state: &mut State, now: &Zoned) {
    state.skips.set(day_of(now), true, now);
    state.later = None;
}

pub(crate) fn take_back(state: &mut State, now: &Zoned) {
    state.skips.set(day_of(now), false, now);
}
