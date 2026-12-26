//! Later: now isn't the moment, and nobody asks why. Mavie calls again after half an hour, and
//! then the Launch Sequence is at its first step.

use crate::{MovementSlot, Settings, State, day_of, nudges, skip};
use jiff::{
    SignedDuration, Timestamp, Zoned,
    civil::{Date, Time},
};
use serde::{Deserialize, Serialize};

/// How long it lasts.
const LASTS: SignedDuration = SignedDuration::from_mins(30);

/// The last one that the owner asked for. It also stays after its end, because the nudges go
/// by it for the rest of the day.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Later {
    /// The day it counts for, fixed when made so that travelling can't move it.
    pub(crate) day: Date,
    /// The one that the owner was called for. It has nothing to do with any other.
    pub(crate) slot: MovementSlot,
    told_at: Timestamp,
    /// The place in the slot's series of the nudge that was next, which comes at its end.
    /// `None` if it ends before the series begins, after an early start. Then a call of
    /// its own comes at its end, and the series stays as it is.
    pub(crate) first_nudge: Option<usize>,
    /// Whether the owner ended it, by saying so or by what they did.
    #[serde(default)]
    pub(crate) ended: bool,
}

impl Later {
    /// When Mavie comes back.
    pub(crate) fn back_at(&self) -> Timestamp {
        self.told_at + LASTS
    }

    pub(crate) fn is_running(&self, now: &Zoned) -> bool {
        !self.ended && self.back_at() > now.timestamp()
    }
}

/// What the app needs to know of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LaterShown {
    pub(crate) slot: MovementSlot,
    /// When Mavie comes back, unless `ended`.
    pub(crate) back_at: Timestamp,
    /// Whether a push comes then.
    pub(crate) calls_back: bool,
    pub(crate) ended: bool,
    /// Until when Mavie doesn't sleep, or whoever taps a late nudge wouldn't find its step.
    pub(crate) up_until: Timestamp,
    /// Whether the slot's own Launch Sequence is still to come. Then the first step only stands
    /// until `up_until`.
    pub(crate) is_early: bool,
}

impl LaterShown {
    pub(crate) fn is_running(&self, now: &Zoned) -> bool {
        !self.ended && self.back_at > now.timestamp()
    }
}

/// That of today, unless something else matters more, such as a check-in or another slot.
pub(crate) fn shown(state: &State, gets_pushes: bool, now: &Zoned) -> Option<LaterShown> {
    let today = day_of(now);
    let later = later_on(state, today, nudges::nudged_slot(state, today)?)?;
    let back_at = later.back_at();
    // Also if silent hours leave no nudge: the owner may still want to go after it.
    let at_least = back_at + nudges::LAST_USEFUL_FOR;
    let is_early = later.first_nudge.is_none();
    let last = nudges::last_useful_until(state, now).filter(|_| !is_early);
    Some(LaterShown {
        slot: later.slot,
        back_at,
        calls_back: gets_pushes && nudges::is_planned_at(state, back_at, now),
        ended: later.ended,
        up_until: last.map_or(at_least, |last| last.max(at_least)),
        is_early,
    })
}

/// Saying it again while it lasts changes nothing. Whatever a skip said before, the owner
/// means to move today.
pub(crate) fn start(state: &mut State, now: &Zoned) {
    let day = day_of(now);
    skip::take_back(state, now);
    // Whoever set off on a day that became a Home Day after its last slot has none.
    let slot = nudges::slot_of(state, day).unwrap_or(MovementSlot::AfterWork);
    let is_running = later_on(state, day, slot).is_some_and(|later| later.is_running(now));
    if is_running {
        return;
    }
    let told_at = now.timestamp();
    let is_early =
        nudges::begin(state, day, slot, now).is_some_and(|begin| told_at + LASTS < begin);
    state.later = Some(Later {
        day,
        slot,
        told_at,
        first_nudge: (!is_early).then(|| nudges::next_number(state, slot, now)),
        ended: false,
    });
    state.set_off = None;
}

/// Whether Mavie could call at the end of a Later that the owner asks for now.
pub(crate) fn ends_before_silence(settings: &Settings, now: &Zoned) -> bool {
    !settings.silence.is_at(&now.saturating_add(LASTS))
}

/// The times of day at which the answer of [`ends_before_silence`] changes.
pub(crate) fn silence_begins_and_ends(settings: &Settings) -> [Time; 2] {
    let silence = settings.silence;
    [silence.from, silence.until].map(|time| time.wrapping_sub(LASTS))
}

/// Puts back the Later that there was for `slot` before it was moved away. Whatever the owner
/// said since then holds.
pub(crate) fn bring_back(state: &mut State, slot: MovementSlot, before: Option<Later>) {
    let is_newer = |now: Later| before.is_none_or(|it| it.told_at != now.told_at);
    let Some(newer) = state.later.filter(|now| is_newer(*now)) else {
        if let Some(before) = before {
            state.nudges.count_call_after(before);
        }
        state.later = before;
        return;
    };
    if newer.slot == slot {
        // It goes on after the nudges that went out before.
        let after_sent = nudges::after_sent(state, newer.day, slot);
        state.later = Some(Later {
            first_nudge: newer.first_nudge.map(|first| first.max(after_sent)),
            ..newer
        });
    }
}

/// `slot` begins anew. A Later that is over no longer matters then.
pub(crate) fn begin_anew(state: &mut State, slot: MovementSlot, now: &Zoned) {
    let Some(later) = later_on(state, day_of(now), slot) else {
        return;
    };
    let later = Later {
        first_nudge: Some(0),
        ..later
    };
    state.later = Some(later).filter(|it| it.is_running(now));
}

/// After a change of when nudges come. A running Later still ends as Mavie said. The series
/// waits for that if it begins before, and otherwise comes on its own after it, unless some of it
/// went out.
pub(crate) fn follow_slot(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let is_ahead = |it: &Later| it.day == today && it.back_at() > now.timestamp();
    let Some(mut later) = state.later.filter(is_ahead) else {
        return;
    };
    let begin = nudges::begin(state, today, later.slot, now);
    let is_early = begin.is_some_and(|begin| later.back_at() < begin);
    let has_begun = nudges::after_sent(state, today, later.slot) > 0;
    match later.first_nudge {
        None if !is_early => {
            later.first_nudge = Some(nudges::next_number(state, later.slot, now));
        }
        Some(_) if is_early && !has_begun => later.first_nudge = None,
        _ => {}
    }
    state.later = Some(later);
}

/// The nudges stay where it moved them.
pub(crate) fn end(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if let Some(later) = state.later.as_mut().filter(|it| it.day == today) {
        later.ended = true;
    }
    state.set_aside.end_laters();
}

/// When the Later ends that runs at that time, unless the owner ended it.
/// Unlike [`later_on`], it doesn't matter which slot the day goes by, or whether by any.
pub(crate) fn end_at(state: &State, at: Timestamp) -> Option<Timestamp> {
    let later = state.later.filter(|later| !later.ended)?;
    (later.told_at <= at && at < later.back_at()).then_some(later.back_at())
}

/// The last Later on `day` that is about `slot`, if there was one.
pub(crate) fn later_on(state: &State, day: Date, slot: MovementSlot) -> Option<Later> {
    let later = state.later?;
    ((later.day, later.slot) == (day, slot)).then_some(later)
}

/// The slot that the last Later of `day` was about.
pub(crate) fn slot_on(state: &State, day: Date) -> Option<MovementSlot> {
    let later = state.later.filter(|later| later.day == day)?;
    Some(later.slot)
}
