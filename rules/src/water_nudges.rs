//! The Nudges for Water. Each time of the day has at most one, and nothing follows it up.

use crate::{Message, Page, Push, State, day_of, giving_way, timestamp, vacation, wordings};
use jiff::{SignedDuration, Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, time::Duration};

/// How long each one is worth sending.
const USEFUL_FOR: SignedDuration = SignedDuration::from_hours(1);
/// How far to look for the next one, as for the Meal Question: enough bottles, a day of Rest, a
/// Nudge for Movement or travelling only keep it from today or a day next to it.
const DAYS_TO_SEARCH: usize = 4;

/// Which of the three times of a day. What they are is up to the owner, but not their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaterTime {
    Midday,
    Afternoon,
    Evening,
}

impl WaterTime {
    /// In the order of the day.
    pub const ALL: [Self; 3] = [Self::Midday, Self::Afternoon, Self::Evening];

    /// With fewer bottles than that by its time, the owner is behind a target of so many.
    fn needs(self, target: u8) -> u8 {
        match self {
            Self::Midday => 1,
            Self::Afternoon => (target / 2).max(1),
            Self::Evening => target,
        }
    }

    fn message(self) -> Message {
        match self {
            Self::Midday => Message::WaterMidday,
            Self::Afternoon => Message::WaterAfternoon,
            Self::Evening => Message::WaterEvening,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Nudge {
    day: Date,
    part: WaterTime,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Planned {
    nudge: Nudge,
    at: Timestamp,
    /// Whether it waits for the end of a Later, which can also have ended early since.
    was_moved: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct WaterNudges {
    /// The next one.
    planned: Option<Planned>,
    /// The last one that went out. None from before it comes after that.
    last_sent: Option<Nudge>,
}

impl WaterNudges {
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.planned.map(|planned| planned.at)
    }

    /// Forgets the next one, which is then planned anew.
    pub(crate) fn forget_planned(&mut self) {
        self.planned = None;
    }
}

/// Plans the next one again, because anything may have changed whether and when to nudge. One
/// whose time has come is left for its alarm. Any other time is in the future.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    let is_kept = |it: Planned| vacation::keeps_plan(state, it.nudge.day, it.at, now);
    if due(state, now).is_some() || state.water_nudges.planned.is_some_and(is_kept) {
        return;
    }
    state.water_nudges.planned = vacation::first_day_there(state, day_of(now))
        .series(1.day())
        .take(DAYS_TO_SEARCH)
        .flat_map(of_day)
        .filter(|nudge| is_open(state, *nudge))
        .find_map(|nudge| {
            let time = time_of(state, nudge, now)?;
            let is_worth_it = now.timestamp() < useful_until(state, nudge, time, now)?;
            let at = giving_way::after_later(state, time.max(now.timestamp()));
            let is_ahead = at > now.timestamp() && at < over_at(state, nudge, now)?;
            let is_free = !giving_way::is_for_movement(state, nudge.day, at, now);
            let was_moved = at != usual_time(state, nudge, now)?;
            (is_worth_it && is_ahead && is_free).then_some(Planned {
                nudge,
                at,
                was_moved,
            })
        });
}

/// Returns the push if one is due. Asking again can't send it twice.
pub(crate) fn take_due(state: &mut State, now: &Zoned) -> Option<Push> {
    let (nudge, useful_for) = due(state, now)?;
    state.water_nudges.last_sent = Some(nudge);
    let push = Push {
        message: nudge.part.message(),
        wording: wordings::FIRST,
        opens: Page::Home,
        useful_for,
        test_push: None,
        note: None,
    };
    Some(push.only_before(state.settings.silence, now))
}

/// The nudge that an alarm would bring now.
pub(crate) fn due_now(state: &State, now: &Zoned) -> Option<Nudge> {
    due(state, now).map(|(nudge, _)| nudge)
}

/// The nudge whose time has come, and how long it is still worth sending. After a late alarm
/// that can be a later one than planned: only the newest matters.
fn due(state: &State, now: &Zoned) -> Option<(Nudge, Duration)> {
    let has_come =
        |nudge: &Nudge| time_of(state, *nudge, now).is_some_and(|at| at <= now.timestamp());
    let newest = of_day(day_of(now)).into_iter().rfind(has_come)?;
    let is_free = giving_way::after_later(state, now.timestamp()) == now.timestamp()
        && !giving_way::is_for_movement(state, newest.day, now.timestamp(), now);
    if state.settings.silence.is_at(now) || !is_open(state, newest) || !is_free {
        return None;
    }
    let ends = useful_until(state, newest, time_of(state, newest, now)?, now)?;
    let useful_for = Duration::try_from(ends.duration_since(now.timestamp())).ok()?;
    (!useful_for.is_zero()).then_some((newest, useful_for))
}

/// The one that the owner set.
fn usual_time(state: &State, nudge: Nudge, now: &Zoned) -> Option<Timestamp> {
    timestamp(nudge.day, state.settings.water_times.of(nudge.part), now)
}

/// When the time of `nudge` is, or was if its alarm is still to come. A Later that ended early
/// leaves it where it moved it.
fn time_of(state: &State, nudge: Nudge, now: &Zoned) -> Option<Timestamp> {
    let usual = usual_time(state, nudge, now)?;
    if usual > now.timestamp() {
        return Some(usual);
    }
    let planned = state.water_nudges.planned?;
    let has_come = planned.at <= now.timestamp();
    match nudge.cmp(&planned.nudge) {
        Ordering::Equal if has_come || planned.was_moved => Some(planned.at),
        Ordering::Greater if has_come => Some(usual),
        _ => None,
    }
}

/// Until when `nudge` is worth sending if its time is `at`.
fn useful_until(state: &State, nudge: Nudge, at: Timestamp, now: &Zoned) -> Option<Timestamp> {
    Some(over_at(state, nudge, now)?.min(at + USEFUL_FOR))
}

/// When the next one's time is. After the evening's, that is when the Meal Question may come, so
/// that the two never go out together.
fn over_at(state: &State, nudge: Nudge, now: &Zoned) -> Option<Timestamp> {
    let next = WaterTime::ALL.into_iter().find(|part| *part > nudge.part);
    let next = next.map_or(state.settings.meals_at, |part| {
        state.settings.water_times.of(part)
    });
    timestamp(nudge.day, next, now)
}

fn of_day(day: Date) -> [Nudge; 3] {
    WaterTime::ALL.map(|part| Nudge { day, part })
}

/// Whether the owner is behind for it, and neither it nor a later one went out.
fn is_open(state: &State, nudge: Nudge) -> bool {
    state.water_nudges.last_sent.is_none_or(|last| nudge > last)
        && state.bottles.on(nudge.day) < nudge.part.needs(state.settings.water_target)
        && !giving_way::gets_none(state, nudge.day)
}
