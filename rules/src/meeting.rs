//! The owner is in a meeting and can't act on a nudge now. Mavie calls again half an hour
//! later, and then the Launch Sequence is at its first step.

use crate::{MovementSlot, Settings, State, day_of, nudges, skip};
use jiff::{
    SignedDuration, Timestamp, Zoned,
    civil::{Date, Time},
};
use serde::{Deserialize, Serialize};

/// How long a meeting takes, as far as Mavie knows.
const LASTS: SignedDuration = SignedDuration::from_mins(30);

/// The last one that the owner told about. It also stays after its end, because the nudges go
/// by it for the rest of the day.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Meeting {
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
    /// The one that the owner was called for. It has nothing to do with any other.
    pub(crate) slot: MovementSlot,
    told_at: Timestamp,
    /// The place in the slot's series of the nudge that was next, which comes at the end of the
    /// meeting. `None` if it ends before the series begins, after an early start. Then a call of
    /// its own comes at its end, and the series stays as it is.
    pub(crate) first_nudge: Option<usize>,
    /// Whether the owner ended it, by saying so or by what they did.
    #[serde(default)]
    pub(crate) ended: bool,
}

impl Meeting {
    /// When Mavie comes back.
    pub(crate) fn back_at(&self) -> Timestamp {
        self.told_at + LASTS
    }
}

/// What the app needs to know of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MeetingShown {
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

impl MeetingShown {
    pub(crate) fn is_running(&self, now: &Zoned) -> bool {
        !self.ended && self.back_at > now.timestamp()
    }
}

/// Today's meeting, unless something else matters more, such as a check-in or another slot.
pub(crate) fn shown(state: &State, gets_pushes: bool, now: &Zoned) -> Option<MeetingShown> {
    let today = day_of(now);
    let meeting = meeting_on(state, today, nudges::nudged_slot(state, today)?)?;
    let back_at = meeting.back_at();
    // Also if silent hours leave no nudge: the owner may still want to go after the meeting.
    let at_least = back_at + nudges::LAST_USEFUL_FOR;
    let is_early = meeting.first_nudge.is_none();
    let last = nudges::last_useful_until(state, now).filter(|_| !is_early);
    Some(MeetingShown {
        slot: meeting.slot,
        back_at,
        calls_back: gets_pushes && nudges::is_planned_at(state, back_at, now),
        ended: meeting.ended,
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
    let is_running = meeting_on(state, day, slot)
        .is_some_and(|meeting| !meeting.ended && meeting.back_at() > now.timestamp());
    if is_running {
        return;
    }
    let told_at = now.timestamp();
    let is_early =
        nudges::begin(state, day, slot, now).is_some_and(|begin| told_at + LASTS < begin);
    state.meeting = Some(Meeting {
        day,
        slot,
        told_at,
        first_nudge: (!is_early).then(|| nudges::next_number(state, slot, now)),
        ended: false,
    });
    state.set_off = None;
}

/// Whether Mavie could call at the end of a meeting that the owner tells about now.
pub(crate) fn ends_before_silence(settings: &Settings, now: &Zoned) -> bool {
    !settings.silence.is_at(&now.saturating_add(LASTS))
}

/// The times of day at which the answer of [`ends_before_silence`] changes.
pub(crate) fn silence_begins_and_ends(settings: &Settings) -> [Time; 2] {
    let silence = settings.silence;
    [silence.from, silence.until].map(|time| time.wrapping_sub(LASTS))
}

/// The owner moved the slot, and its whole series is still ahead, as if they had just picked it. A
/// meeting that is over no longer matters then. A running one still ends as Mavie said.
pub(crate) fn begin_series_again(state: &mut State, slot: MovementSlot, now: &Zoned) {
    let today = day_of(now);
    let begin = nudges::begin(state, today, slot, now);
    state.meeting = state.meeting.take().and_then(|mut meeting| {
        if (meeting.day, meeting.slot) != (today, slot) {
            return Some(meeting);
        }
        let is_running = !meeting.ended && meeting.back_at() > now.timestamp();
        let is_early = begin.is_some_and(|begin| meeting.back_at() < begin);
        meeting.first_nudge = (!is_early).then_some(0);
        is_running.then_some(meeting)
    });
}

/// After a change of when nudges come. If the series now begins before the end of an early
/// meeting, it waits for that too.
pub(crate) fn follow_slot(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let ahead = |it: &Meeting| {
        it.day == today && it.first_nudge.is_none() && it.back_at() > now.timestamp()
    };
    let Some(meeting) = state.meeting.filter(ahead) else {
        return;
    };
    let begin = nudges::begin(state, today, meeting.slot, now);
    if begin.is_some_and(|begin| begin <= meeting.back_at()) {
        let next = nudges::next_number(state, meeting.slot, now);
        state.meeting = Some(Meeting {
            first_nudge: Some(next),
            ..meeting
        });
    }
}

/// The nudges stay where the meeting moved them.
pub(crate) fn end(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if let Some(meeting) = state.meeting.as_mut().filter(|it| it.day == today) {
        meeting.ended = true;
    }
}

/// When the meeting ends that the owner is in at that time, unless they said that it is over.
/// Unlike [`meeting_on`], it doesn't matter which slot the day goes by, or whether by any.
pub(crate) fn end_at(state: &State, at: Timestamp) -> Option<Timestamp> {
    let meeting = state.meeting.filter(|meeting| !meeting.ended)?;
    (meeting.told_at <= at && at < meeting.back_at()).then_some(meeting.back_at())
}

/// The last meeting that the owner was called for by `slot` on `day`, if there was one.
pub(crate) fn meeting_on(state: &State, day: Date, slot: MovementSlot) -> Option<Meeting> {
    let meeting = state.meeting?;
    ((meeting.day, meeting.slot) == (day, slot)).then_some(meeting)
}

/// The slot that the last meeting of `day` was about.
pub(crate) fn slot_on(state: &State, day: Date) -> Option<MovementSlot> {
    let meeting = state.meeting.filter(|meeting| meeting.day == day)?;
    Some(meeting.slot)
}
