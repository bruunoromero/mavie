//! The Nudges for Movement: they call the owner around the slot that a Home Day goes by, until
//! the owner responds or the last one is over.

use crate::{
    Answer, Message, MovementSlot, Page, Push, Settings, State, answer_on, comeback, day_of,
    later::{Later, later_on, slot_on},
    launch_sequence::{is_at_second_step, is_tiny, set_off_at},
    on_day, timestamp, unanswered_slot, vacation, wants_movement, wordings,
};
use jiff::{SignedDuration, Timestamp, ToSpan, Zoned, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How many there are for a slot.
pub(crate) const SERIES: usize = 4;
/// The places in that series of those that can carry one of the owner's notes, unless the owner
/// wants one in every nudge.
const WITH_NOTE: [usize; 2] = [1, 3];
/// Each one is worth sending until the next one's time, but no longer than this.
pub(crate) const LAST_USEFUL_FOR: SignedDuration = SignedDuration::from_mins(30);
/// The least time from setting off to the next nudge, and between those after it. Those after
/// a Later are as far apart.
const APART: SignedDuration = SignedDuration::from_mins(10);
/// How far to look for the next one. The question comes first on every Home Day, and every
/// event plans anew, so this only matters if that day has none left.
const DAYS_TO_SEARCH: usize = 14;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Nudges {
    /// The next one to go out.
    planned: Option<Planned>,
    /// Those that went out, of the newest day and the one before, which travelling can bring
    /// back.
    sent: Vec<Nudge>,
    /// When the last of them did. Only what must stay away from it goes by that.
    last_sent_at: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Nudge {
    day: Date,
    slot: MovementSlot,
    place: Place,
}

impl Nudge {
    fn is_in_series_of(&self, day: Date, slot: MovementSlot) -> bool {
        (self.day, self.slot) == (day, slot) && number(self).is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Place {
    /// In the series for the slot, from 0 on.
    InSeries(usize),
    /// Before the series: the call at the end of an early Later, at this time.
    AfterEarlyLater(Timestamp),
}

impl Place {
    /// Whether one here comes too late once `other` went out.
    fn is_over_after(self, other: Self) -> bool {
        match (self, other) {
            (Self::InSeries(it), Self::InSeries(other)) => other >= it,
            (Self::AfterEarlyLater(it), Self::AfterEarlyLater(other)) => other >= it,
            _ => false,
        }
    }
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

    /// Those of the series for `slot` on `day`.
    pub(crate) fn sent_of(&self, day: Date, slot: MovementSlot) -> Vec<Nudge> {
        let sent = self.sent.iter().copied();
        sent.filter(|it| it.is_in_series_of(day, slot)).collect()
    }

    /// They count no longer.
    pub(crate) fn forget_sent(&mut self, day: Date, slot: MovementSlot) {
        self.sent.retain(|it| !it.is_in_series_of(day, slot));
    }

    /// Those that count again, unless they still do.
    pub(crate) fn bring_back(&mut self, sent: Vec<Nudge>) {
        self.sent.retain(|it| !sent.contains(it));
        self.sent.extend(sent);
    }

    /// The same as if the call at the end of `later` had been the first nudge after it, if that
    /// call went out.
    pub(crate) fn count_call_after(&mut self, later: Later) {
        let Some(first) = later.first_nudge else {
            return;
        };
        let nudge = |place| Nudge {
            day: later.day,
            slot: later.slot,
            place,
        };
        if self.is_over(nudge(Place::AfterEarlyLater(later.back_at()))) {
            self.sent.push(nudge(Place::InSeries(first)));
        }
    }

    /// Forgets the next one, which is then planned anew.
    pub(crate) fn forget_planned(&mut self) {
        self.planned = None;
    }

    /// Whether `nudge` or a later one of its series went out.
    fn is_over(&self, nudge: Nudge) -> bool {
        self.sent.iter().any(|sent| {
            (sent.day, sent.slot) == (nudge.day, nudge.slot)
                && nudge.place.is_over_after(sent.place)
        })
    }

    /// Whether `nudge` is the one that the end of `later` brings.
    fn is_first_after(&self, later: Later, nudge: Nudge) -> bool {
        match (later.first_nudge, nudge.place) {
            (Some(first), Place::InSeries(_)) => !self.is_over(Nudge {
                place: Place::InSeries(first),
                ..nudge
            }),
            (None, Place::AfterEarlyLater(_)) => true,
            _ => false,
        }
    }
}

/// When each nudge goes out, in minutes from the start of the slot, as long as the owner
/// didn't set off.
pub(crate) fn from_slot(settings: &Settings) -> [i64; SERIES] {
    [-i64::from(settings.first_nudge), -5, 5, 15]
}

/// Plans the next nudge again, because anything may have changed whether and when to call. One
/// whose time has come is left for its alarm. Any other time is in the future, so that nothing
/// is sent at once when a slot is picked late.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    if due(state, now).is_some() {
        return;
    }
    state.nudges.planned = vacation::first_day_there(state, day_of(now))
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
    let note = if carries_note(&state.settings, message, nudge) {
        state.nudge_notes.take_next(&state.fuel)
    } else {
        None
    };
    let nudges = &mut state.nudges;
    let day_before = nudge.day.saturating_sub(1.day());
    nudges.sent.retain(|sent| sent.day >= day_before);
    nudges.sent.push(nudge);
    nudges.last_sent_at = Some(now.timestamp());
    if matches!(nudge.place, Place::InSeries(_)) {
        state.set_aside.let_go(nudge.day, nudge.slot);
    }
    let push = Push {
        message,
        wording: wordings::FIRST,
        opens: Page::Home,
        useful_for,
        test_push: None,
        note,
    };
    Some(push.only_before(state.settings.silence, now))
}

/// When the last nudge goes out that is still to come today.
pub(crate) fn last_today(state: &State, now: &Zoned) -> Option<Timestamp> {
    let last = left(state, day_of(now), now.time_zone()).pop()?;
    (last.at > now.timestamp()).then_some(last.at)
}

/// When the last one that went out did, on any day, and those that are still to come on `day`.
pub(crate) fn times_around(state: &State, day: Date, now: &Zoned) -> Vec<Timestamp> {
    let to_come = left(state, day, now.time_zone()).into_iter();
    let to_come = to_come.map(|it| it.at).filter(|at| *at > now.timestamp());
    let sent = state.nudges.last_sent_at;
    sent.into_iter().chain(to_come).collect()
}

/// When the first and the last nudge for the slot of `day` have their time, whether or not they
/// went out. The call at the end of an early Later isn't one of them.
pub(crate) fn calls_for_slot(
    state: &State,
    day: Date,
    zone: &TimeZone,
) -> Option<(Timestamp, Timestamp)> {
    let mut series = series(state, day, zone);
    series.retain(|it| matches!(it.nudge.place, Place::InSeries(_)));
    Some((series.first()?.at, series.last()?.at))
}

/// Whether a nudge is planned for exactly then.
pub(crate) fn is_planned_at(state: &State, at: Timestamp, now: &Zoned) -> bool {
    let left = left(state, day_of(now), now.time_zone());
    left.iter().any(|it| it.at == at)
}

/// When the last nudge of today is no longer worth tapping, also if it went out.
pub(crate) fn last_useful_until(state: &State, now: &Zoned) -> Option<Timestamp> {
    let last = series(state, day_of(now), now.time_zone()).pop()?;
    Some(last.at + LAST_USEFUL_FOR)
}

/// The nudge that an alarm would bring now.
pub(crate) fn due_now(state: &State, now: &Zoned) -> Option<Nudge> {
    due(state, now).map(|(nudge, _)| nudge)
}

/// The nudge whose time has come, and how long it is still worth sending. After a late alarm
/// that can be a later one than planned: only the newest matters.
fn due(state: &State, now: &Zoned) -> Option<(Nudge, Duration)> {
    let planned = state.nudges.planned?;
    // None is planned in the silent hours, but its alarm can come late.
    if planned.at > now.timestamp() || state.settings.silence.is_at(now) {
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
    let at_most = left[newest].at + LAST_USEFUL_FOR;
    let ends = left
        .get(newest + 1)
        .map_or(at_most, |next| next.at.min(at_most));
    let useful_for = Duration::try_from(ends.duration_since(now.timestamp())).ok()?;
    (!useful_for.is_zero()).then_some((left[newest].nudge, useful_for))
}

/// When the first nudge of `slot` on `day` goes out by itself.
pub(crate) fn begin(
    state: &State,
    day: Date,
    slot: MovementSlot,
    now: &Zoned,
) -> Option<Timestamp> {
    timestamp(day, state.settings.nudged_from(slot), now)
}

fn number(nudge: &Nudge) -> Option<usize> {
    match nudge.place {
        Place::InSeries(number) => Some(number),
        Place::AfterEarlyLater(_) => None,
    }
}

/// The place in the series for `slot` of the nudge that is next today, or of one more if none
/// is left.
pub(crate) fn next_number(state: &State, slot: MovementSlot, now: &Zoned) -> usize {
    let today = day_of(now);
    let left = left(state, today, now.time_zone());
    let mut ahead = left.iter().filter(|it| it.at > now.timestamp());
    if let Some(next) = ahead.find_map(|it| number(&it.nudge)) {
        return next;
    }
    after_sent(state, today, slot).max(SERIES)
}

/// The place in the series for `slot` after the last nudge that went out on `day`.
pub(crate) fn after_sent(state: &State, day: Date, slot: MovementSlot) -> usize {
    let sent = state.nudges.sent.iter();
    let of_slot = sent.filter(|sent| (sent.day, sent.slot) == (day, slot));
    let after = of_slot.filter_map(number).map(|number| number + 1).max();
    after.unwrap_or_default()
}

/// The nudges of `day` that didn't go out and wouldn't come after a later one that did, in
/// order. Their time can be over.
fn left(state: &State, day: Date, zone: &TimeZone) -> Vec<Planned> {
    let mut left = series(state, day, zone);
    left.retain(|it| !state.nudges.is_over(it.nudge));
    left
}

/// All nudges of `day` as they are planned now, in order. None is in the silent hours.
fn series(state: &State, day: Date, zone: &TimeZone) -> Vec<Planned> {
    let Some(slot) = nudged_slot(state, day) else {
        return Vec::new();
    };
    let mut series = match later_on(state, day, slot) {
        Some(later) => after_later(state, day, later, zone),
        None => around_slot(state, day, slot, zone),
    };
    if let Some(set_off) = set_off_at(state, day) {
        // Those that were still to come leave time to arrive, and then stay apart.
        series.retain(|it| it.at > set_off);
        let mut before = set_off;
        for it in &mut series {
            it.at = it.at.max(before + APART);
            before = it.at;
        }
    }
    let silence = state.settings.silence;
    series.retain(|it| !silence.is_at(&it.at.to_zoned(zone.clone())));
    series
}

fn around_slot(state: &State, day: Date, slot: MovementSlot, zone: &TimeZone) -> Vec<Planned> {
    let starts = on_day(day, state.settings.slot_times.of(slot));
    let planned = from_slot(&state.settings)
        .into_iter()
        .enumerate()
        .filter_map(|(number, minutes)| {
            let at = starts.saturating_add(minutes.minutes());
            Some(Planned {
                nudge: Nudge {
                    day,
                    slot,
                    place: Place::InSeries(number),
                },
                at: at.to_zoned(zone.clone()).ok()?.timestamp(),
            })
        });
    planned.collect()
}

/// Those that were still to come when the owner asked for Later, or one more if there
/// was none. After an early one, all of the slot and one before them.
fn after_later(state: &State, day: Date, later: Later, zone: &TimeZone) -> Vec<Planned> {
    let mut at = later.back_at();
    let Some(first) = later.first_nudge else {
        let nudge = Nudge {
            day,
            slot: later.slot,
            place: Place::AfterEarlyLater(at),
        };
        let mut series = around_slot(state, day, later.slot, zone);
        series.push(Planned { nudge, at });
        // Travelling moves the slot, but not its end.
        series.sort_by_key(|it| it.at);
        return series;
    };
    let planned = (first..SERIES.max(first + 1)).map(|number| {
        let nudge = Nudge {
            day,
            slot: later.slot,
            place: Place::InSeries(number),
        };
        let planned = Planned { nudge, at };
        at += APART;
        planned
    });
    planned.collect()
}

fn message(state: &State, nudge: Nudge) -> Message {
    let sent = &state.nudges.sent;
    let is_first_today = sent.iter().all(|sent| sent.day != nudge.day);
    let later = later_on(state, nudge.day, nudge.slot);
    if is_tiny(state, nudge.day) {
        return Message::NudgeTinyVersion;
    }
    if is_at_second_step(state, nudge.day) {
        return Message::NudgeOnTheWay;
    }
    if comeback::is_due(state, nudge.day) {
        return Message::NudgeComeback;
    }
    // Whoever ended it isn't called as after one.
    if later.is_some_and(|it| !it.ended && state.nudges.is_first_after(it, nudge)) {
        return Message::NudgeAfterLater;
    }
    let was_moved = later.is_some_and(|it| it.first_nudge.is_some());
    match nudge.place {
        // The owner wanted to go long ago.
        Place::AfterEarlyLater(_) => Message::NudgeAfter,
        Place::InSeries(number) => match from_slot(&state.settings).get(number) {
            _ if number + 1 >= SERIES => Message::NudgeLast,
            // The time it had around the slot is over.
            _ if was_moved => Message::NudgeAfter,
            // It says that the slot is still to come.
            Some(..0) if is_first_today => Message::NudgeFirst,
            Some(..0) => Message::NudgeBefore,
            Some(0..) | None => Message::NudgeAfter,
        },
    }
}

/// Not one with something of its own to say, whatever its place in the series.
fn carries_note(settings: &Settings, message: Message, nudge: Nudge) -> bool {
    let is_about_slot = matches!(
        message,
        Message::NudgeBefore | Message::NudgeAfter | Message::NudgeLast | Message::NudgeComeback
    );
    let is_its_turn = WITH_NOTE.map(Place::InSeries).contains(&nudge.place);
    is_about_slot && (is_its_turn || settings.note_in_every_nudge)
}

/// The slot that `day` goes by, as long as it wants nudges: they end here, and nowhere else,
/// once the owner has responded.
pub(crate) fn nudged_slot(state: &State, day: Date) -> Option<MovementSlot> {
    wants_movement(state, day)
        .then(|| slot_of(state, day))
        .flatten()
}

/// The slot that `day` goes by, whether or not it wants nudges.
pub(crate) fn slot_of(state: &State, day: Date) -> Option<MovementSlot> {
    match answer_on(state, day) {
        Some(Answer::Slot(slot)) => Some(slot),
        Some(Answer::Skip) | None => unanswered_slot(state, day).or_else(|| slot_on(state, day)),
    }
}
