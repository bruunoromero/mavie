//! What follows today when the owner gives a slot another time. If its whole series is ahead with
//! that, it comes as if they had just picked it. Otherwise what went out still counts. Either way
//! what belongs to the time before is kept until one of the nudges at the new time goes out, so
//! that whoever puts back a mistyped time finds it again.

use crate::{
    MovementSlot, State, day_of,
    later::{self, Later},
    nudges::{self, Nudge},
};
use jiff::{
    Zoned,
    civil::{Date, Time},
};
use serde::{Deserialize, Serialize};

/// By slot. Those of another day no longer matter.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct SetAside(Vec<BeforeMove>);

/// What there was before the slot was moved.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct BeforeMove {
    day: Date,
    slot: MovementSlot,
    /// When it was.
    starts: Time,
    /// The nudges that went out.
    sent: Vec<Nudge>,
    later: Option<Later>,
}

impl SetAside {
    /// The owner went on to something else, so no Later comes back.
    pub(crate) fn forget_laters(&mut self) {
        for it in &mut self.0 {
            it.later = None;
        }
    }

    pub(crate) fn end_laters(&mut self) {
        for later in self.0.iter_mut().filter_map(|it| it.later.as_mut()) {
            later.ended = true;
        }
    }

    /// A nudge of the slot's series went out at its new time: the move is final.
    pub(crate) fn let_go(&mut self, day: Date, slot: MovementSlot) {
        self.0.retain(|it| (it.day, it.slot) != (day, slot));
    }
}

/// Call it once `slot` has its new time. `was` is the one before.
pub(crate) fn follow(state: &mut State, slot: MovementSlot, was: Time, now: &Zoned) {
    let first = bring_back(state, slot, now).unwrap_or(was);
    // Travelling, or a later first nudge, can put the series ahead again without a move.
    if state.settings.slot_times.of(slot) != first {
        keep(state, slot, first, now);
        let begin = nudges::begin(state, day_of(now), slot, now);
        if begin.is_some_and(|begin| begin > now.timestamp()) {
            state.nudges.forget_sent(day_of(now), slot);
            later::begin_anew(state, slot, now);
        }
    }
    later::follow_slot(state, now);
}

/// Tells when the slot was before the owner moved it, if anything was kept then.
fn bring_back(state: &mut State, slot: MovementSlot, now: &Zoned) -> Option<Time> {
    let today = day_of(now);
    let all = &mut state.set_aside.0;
    all.retain(|it| it.day == today);
    let before = all.remove(all.iter().position(|it| it.slot == slot)?);
    state.nudges.bring_back(before.sent);
    later::bring_back(state, slot, before.later);
    Some(before.starts)
}

/// Also when the series doesn't begin anew: only the time from before tells whether the next move
/// puts the slot back.
fn keep(state: &mut State, slot: MovementSlot, starts: Time, now: &Zoned) {
    let day = day_of(now);
    let sent = state.nudges.sent_of(day, slot);
    let later = later::later_on(state, day, slot);
    if later.is_some() || !sent.is_empty() {
        state.set_aside.0.push(BeforeMove {
            day,
            slot,
            starts,
            sent,
            later,
        });
    }
}
