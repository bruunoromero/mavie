//! The Nudges for Movement: they call the owner around the slot that a Home Day goes by, until
//! the owner responds or the last one is over.

use crate::{
    Answer, CheckIn, DayKind, Habit, Message, MovementSlot, Page, Push, State, answer_on, day_of,
    is_silent,
    launch_sequence::{is_on_the_way, set_off_at},
    unanswered_slot,
};
use jiff::{SignedDuration, Timestamp, ToSpan, Zoned, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// When each nudge goes out, in minutes from the start of the slot, as long as the owner
/// didn't set off.
const FROM_SLOT: [i64; 4] = [-15, -5, 5, 15];
/// The places in that series of those that can carry one of the owner's notes.
const WITH_NOTE: [usize; 2] = [1, 3];
/// How long before its slot the first nudge goes out.
pub(crate) const FIRST_BEFORE_SLOT: SignedDuration = SignedDuration::from_mins(-FROM_SLOT[0]);
/// Each one is worth sending until the next one's time. This is for the last.
const LAST_USEFUL_FOR: SignedDuration = SignedDuration::from_mins(30);
/// The least time from setting off to the next nudge, and between those after it.
const APART_ON_THE_WAY: SignedDuration = SignedDuration::from_mins(10);
/// How far to look for the next one. The question comes first on every Home Day, and every
/// event plans anew, so this only matters if that day's question was asked before.
const DAYS_TO_SEARCH: usize = 14;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Nudges {
    /// The next one to go out.
    planned: Option<Planned>,
    /// Those that went out, of the newest day and the one before, which travelling can bring
    /// back.
    sent: Vec<Nudge>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Nudge {
    day: Date,
    slot: MovementSlot,
    /// Its place in the series for that slot, from 0 on.
    number: usize,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Planned {
    nudge: Nudge,
    at: Timestamp,
}

impl Nudges {
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.planned.map(|planned| planned.at)
    }

    /// Whether `nudge` or a later one of its series went out.
    fn is_over(&self, nudge: Nudge) -> bool {
        self.sent.iter().any(|sent| {
            (sent.day, sent.slot) == (nudge.day, nudge.slot) && sent.number >= nudge.number
        })
    }
}

/// Plans the next nudge again, because anything may have changed whether and when to call. One
/// whose time has come is left for its alarm. Any other time is in the future, so that nothing
/// is sent at once when a slot is picked late.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    if due(state, now).is_some() {
        return;
    }
    state.nudges.planned = day_of(now)
        .series(1.day())
        .take(DAYS_TO_SEARCH)
        .flat_map(|day| left(state, day, now.time_zone()))
        .find(|nudge| nudge.at > now.timestamp());
}

/// Returns the nudge to send now, if there is one. Its time is then over, and so is that of
/// those before it, so asking again can't send it twice.
pub(crate) fn take_due(state: &mut State, now: &Zoned) -> Option<Push> {
    let (nudge, useful_for) = due(state, now)?;
    let message = message(state, nudge);
    let note = if carries_note(message, nudge) {
        state.nudge_notes.take_next(&state.fuel)
    } else {
        None
    };
    let nudges = &mut state.nudges;
    let day_before = nudge.day.saturating_sub(1.day());
    nudges.sent.retain(|sent| sent.day >= day_before);
    nudges.sent.push(nudge);
    let push = Push {
        message,
        opens: Page::Home,
        useful_for,
        test_push: None,
        note,
    };
    Some(push.only_before_silence(now))
}

/// When the last nudge goes out that is still to come today.
pub(crate) fn last_today(state: &State, now: &Zoned) -> Option<Timestamp> {
    let last = left(state, day_of(now), now.time_zone()).pop()?;
    (last.at > now.timestamp()).then_some(last.at)
}

/// The nudge whose time has come, and how long it is still worth sending. After a late alarm
/// that can be a later one than planned: only the newest matters.
fn due(state: &State, now: &Zoned) -> Option<(Nudge, Duration)> {
    let planned = state.nudges.planned?;
    // No slot is near the silent hours, but nothing may ever be sent in them.
    if planned.at > now.timestamp() || is_silent(now) {
        return None;
    }
    let left = left(state, day_of(now), now.time_zone());
    // It is no longer among them after another answer, or if its alarm comes only on another
    // day.
    let from = left.iter().position(|it| it.nudge == planned.nudge)?;
    let come = left[from..]
        .iter()
        .take_while(|it| it.at <= now.timestamp());
    let newest = from + come.count().checked_sub(1)?;
    let ends = match left.get(newest + 1) {
        Some(next) => next.at,
        None => left[newest].at + LAST_USEFUL_FOR,
    };
    let useful_for = Duration::try_from(ends.duration_since(now.timestamp())).ok()?;
    (!useful_for.is_zero()).then_some((left[newest].nudge, useful_for))
}

/// The nudges of `day` that didn't go out and wouldn't come after a later one that did, in
/// order. Their time can be over.
fn left(state: &State, day: Date, zone: &TimeZone) -> Vec<Planned> {
    let Some(slot) = nudged_slot(state, day) else {
        return Vec::new();
    };
    let starts = day.to_datetime(slot.starts());
    let mut series: Vec<_> = FROM_SLOT
        .iter()
        .enumerate()
        .filter_map(|(number, minutes)| {
            let at = starts.saturating_add(minutes.minutes());
            Some(Planned {
                nudge: Nudge { day, slot, number },
                at: at.to_zoned(zone.clone()).ok()?.timestamp(),
            })
        })
        .collect();
    if let Some(set_off) = set_off_at(state, day) {
        // Those that were still to come leave time to arrive, and then stay apart.
        series.retain(|it| it.at > set_off);
        let mut before = set_off;
        for it in &mut series {
            it.at = it.at.max(before + APART_ON_THE_WAY);
            before = it.at;
        }
    }
    series.retain(|it| !state.nudges.is_over(it.nudge));
    series
}

fn message(state: &State, nudge: Nudge) -> Message {
    let sent = &state.nudges.sent;
    let is_first_today = sent.iter().all(|sent| sent.day != nudge.day);
    match FROM_SLOT[nudge.number] {
        _ if is_on_the_way(state, nudge.day) => Message::NudgeOnTheWay,
        _ if nudge.number + 1 == FROM_SLOT.len() => Message::NudgeLast,
        // It says that the slot is still to come.
        ..0 if is_first_today => Message::NudgeFirst,
        ..0 => Message::NudgeBefore,
        0.. => Message::NudgeAfter,
    }
}

/// Not one with something of its own to say, whatever its place in the series.
fn carries_note(message: Message, nudge: Nudge) -> bool {
    let is_about_slot = matches!(
        message,
        Message::NudgeBefore | Message::NudgeAfter | Message::NudgeLast
    );
    is_about_slot && WITH_NOTE.contains(&nudge.number)
}

/// The slot that `day` goes by, as long as it wants nudges: they end here, and nowhere else,
/// once the owner has responded.
fn nudged_slot(state: &State, day: Date) -> Option<MovementSlot> {
    let check_in = CheckIn {
        habit: Habit::Movement,
        day,
    };
    if state.days.kind(day) == DayKind::Office || state.check_ins.contains(&check_in) {
        return None;
    }
    match answer_on(state, day) {
        Some(Answer::Slot(slot)) => Some(slot),
        Some(Answer::Skip) => None,
        None => unanswered_slot(state, day),
    }
}
