//! What follows today when the owner gives a slot another time. If its whole series is ahead with
//! that, it comes as if they had just picked it. What belongs to the time before is only set aside
//! until one of the new series goes out, so that whoever puts back a mistyped time finds it again.

use crate::{
    MovementSlot, State, day_of,
    meeting::{self, Meeting},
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
    meeting: Option<Meeting>,
}

impl SetAside {
    /// The owner went on to something else, so no meeting comes back.
    pub(crate) fn forget_meetings(&mut self) {
        for it in &mut self.0 {
            it.meeting = None;
        }
    }

    pub(crate) fn end_meetings(&mut self) {
        for meeting in self.0.iter_mut().filter_map(|it| it.meeting.as_mut()) {
            meeting.ended = true;
        }
    }

    /// A nudge of the slot's new series went out: the move is final.
    pub(crate) fn let_go(&mut self, day: Date, slot: MovementSlot) {
        self.0.retain(|it| (it.day, it.slot) != (day, slot));
    }
}

/// Call it once `slot` has its new time. `was` is the one before.
pub(crate) fn follow(state: &mut State, slot: MovementSlot, was: Time, now: &Zoned) {
    let first = bring_back(state, slot, now).unwrap_or(was);
    let begin = nudges::begin(state, day_of(now), slot, now);
    let is_ahead = begin.is_some_and(|begin| begin > now.timestamp());
    // Travelling can put it ahead again without a move.
    if is_ahead && state.settings.slot_times.of(slot) != first {
        set_aside(state, slot, first, now);
    }
    meeting::follow_slot(state, now);
}

/// Tells when the slot was before the owner moved it, if anything was set aside then.
fn bring_back(state: &mut State, slot: MovementSlot, now: &Zoned) -> Option<Time> {
    let today = day_of(now);
    let all = &mut state.set_aside.0;
    all.retain(|it| it.day == today);
    let before = all.remove(all.iter().position(|it| it.slot == slot)?);
    state.nudges.bring_back(before.sent);
    meeting::bring_back(state, slot, before.meeting);
    Some(before.starts)
}

fn set_aside(state: &mut State, slot: MovementSlot, starts: Time, now: &Zoned) {
    let day = day_of(now);
    let sent = state.nudges.take_sent(day, slot);
    let meeting = meeting::meeting_on(state, day, slot);
    meeting::begin_anew(state, slot, now);
    if meeting.is_some() || !sent.is_empty() {
        state.set_aside.0.push(BeforeMove {
            day,
            slot,
            starts,
            sent,
            meeting,
        });
    }
}
