//! Later: now isn't the moment, and nobody asks why. Mavie calls again after half an hour, and
//! then it is time.

use crate::{Settings, State, day_of, days, nudges, skip};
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
    told_at: Timestamp,
    /// The place in the day's series of the nudge that was next, which comes at its end.
    /// `None` if it ends before the series begins. Then a call of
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
    /// When Mavie comes back, unless `ended`.
    pub(crate) back_at: Timestamp,
    /// Whether a push comes then.
    pub(crate) calls_back: bool,
    pub(crate) ended: bool,
    /// Until when Mavie doesn't sleep, or whoever taps a late nudge wouldn't find that it is time.
    pub(crate) up_until: Timestamp,
    /// Whether the day's own Nudges are still to come. Then it is only time until `up_until`.
    pub(crate) is_early: bool,
}

impl LaterShown {
    pub(crate) fn is_running(&self, now: &Zoned) -> bool {
        !self.ended && self.back_at > now.timestamp()
    }
}

/// That of today, unless something else matters more, such as a check-in.
pub(crate) fn shown(state: &State, gets_pushes: bool, now: &Zoned) -> Option<LaterShown> {
    let today = day_of(now);
    nudges::nudged_at(state, today)?;
    let later = later_on(state, today)?;
    let back_at = later.back_at();
    // Also if silent hours leave no nudge: the owner may still want to go after it.
    let at_least = back_at + nudges::LAST_USEFUL_FOR;
    let is_early = later.first_nudge.is_none();
    let last = nudges::last_useful_until(state, now).filter(|_| !is_early);
    Some(LaterShown {
        back_at,
        calls_back: gets_pushes && nudges::is_planned_at(state, back_at, now),
        ended: later.ended,
        up_until: last.map_or(at_least, |last| last.max(at_least)),
        is_early,
    })
}

/// Saying it again while it lasts changes nothing. Whatever a skip said before, the owner
/// means to move today. On a free day, which the app can still show as it was before, there is
/// nothing to come back for.
pub(crate) fn start(state: &mut State, now: &Zoned) {
    let day = day_of(now);
    skip::take_back(state, now);
    let Some(at) = days::time_on(state, day) else {
        return;
    };
    if later_on(state, day).is_some_and(|later| later.is_running(now)) {
        return;
    }
    let told_at = now.timestamp();
    let is_early = nudges::begin(state, day, at, now).is_some_and(|begin| told_at + LASTS < begin);
    state.later = Some(Later {
        day,
        told_at,
        first_nudge: (!is_early).then(|| nudges::next_number(state, now)),
        ended: false,
    });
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

/// After a change of when the first nudge comes. A running Later still ends as Mavie said. The
/// series waits for that if it begins before, and otherwise comes on its own after it, unless some
/// of it went out.
pub(crate) fn follow_first_nudge(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let is_ahead = |it: &Later| it.day == today && it.back_at() > now.timestamp();
    let Some(mut later) = state.later.filter(is_ahead) else {
        return;
    };
    let begin = days::time_on(state, today).and_then(|at| nudges::begin(state, today, at, now));
    let is_early = begin.is_some_and(|begin| later.back_at() < begin);
    let has_begun = nudges::after_sent(state, today) > 0;
    match later.first_nudge {
        None if !is_early => {
            later.first_nudge = Some(nudges::next_number(state, now));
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
}

/// When the Later ends that runs at that time, unless the owner ended it.
pub(crate) fn end_at(state: &State, at: Timestamp) -> Option<Timestamp> {
    let later = state.later.filter(|later| !later.ended)?;
    (later.told_at <= at && at < later.back_at()).then_some(later.back_at())
}

/// The last Later on `day`, if there was one.
pub(crate) fn later_on(state: &State, day: Date) -> Option<Later> {
    state.later.filter(|later| later.day == day)
}
