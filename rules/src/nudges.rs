//! The Nudges for Movement: they call the owner around the time of a Movement Day, until the owner
//! responds or the last one is over.

use crate::{
    Message, Page, Push, Settings, State, comeback, day_of, days,
    later::{Later, later_on},
    on_day, timestamp, vacation, wants_movement, wordings,
};
use jiff::{
    SignedDuration, Timestamp, ToSpan, Zoned,
    civil::{Date, Time},
    tz::TimeZone,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How many there are on a day.
pub(crate) const SERIES: usize = 4;
/// The places in that series of those that can carry one of the owner's notes, unless the owner
/// wants one in every nudge.
const WITH_NOTE: [usize; 2] = [1, 3];
/// Each one is worth sending until the next one's time, but no longer than this.
pub(crate) const LAST_USEFUL_FOR: SignedDuration = SignedDuration::from_mins(30);
/// The time from one nudge after a Later to the next.
const APART: SignedDuration = SignedDuration::from_mins(10);
/// How far to look for the next one. With one Movement Day a week, today's can be over and that of
/// next week freed.
const DAYS_TO_SEARCH: usize = 15;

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
    place: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Place {
    /// In the series of the day, from 0 on.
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

    /// `day` has another time, and none of them went out for that.
    pub(crate) fn begin_anew(&mut self, day: Date) {
        self.sent.retain(|it| it.day != day);
        self.planned = None;
    }

    /// Forgets the next one, which is then planned anew.
    pub(crate) fn forget_planned(&mut self) {
        self.planned = None;
    }

    /// Whether `nudge` or a later one of its series went out.
    fn is_over(&self, nudge: Nudge) -> bool {
        self.sent
            .iter()
            .any(|sent| sent.day == nudge.day && nudge.place.is_over_after(sent.place))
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

/// When each nudge goes out, in minutes from the Movement Time.
pub(crate) fn around(settings: &Settings) -> [i64; SERIES] {
    [-i64::from(settings.first_nudge), -5, 5, 15]
}

/// Plans the next nudge again, because anything may have changed whether and when to call. One
/// whose time has come is left for its alarm. Any other time is in the future, so that nothing
/// is sent at once when a time is picked late.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    if due(state, now).is_some() {
        return;
    }
    state.nudges.planned = vacation::days_to_plan(state, DAYS_TO_SEARCH, now)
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
    // It can be an earlier one than this, which would then follow at once.
    nudges.planned = None;
    let push = Push {
        message,
        wording: wordings::FIRST,
        opens: Page::Home,
        useful_for,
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

/// When the first and the last nudge around the time of `day` have theirs, whether or not they
/// went out, but without those that a Workout keeps away. The call at the end of an early Later
/// isn't one of them.
pub(crate) fn calls_of_day(
    state: &State,
    day: Date,
    zone: &TimeZone,
) -> Option<(Timestamp, Timestamp)> {
    let mut series = series(state, day, zone);
    series.retain(|it| matches!(it.nudge.place, Place::InSeries(_)));
    series.retain(|it| state.workouts.leave_free(it.at));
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
    // It is no longer among them if that day has another time by now, or if its alarm comes only on
    // another day.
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

/// When the first nudge around `at` on `day` goes out by itself.
pub(crate) fn begin(state: &State, day: Date, at: Time, now: &Zoned) -> Option<Timestamp> {
    timestamp(day, state.settings.nudged_from(at), now)
}

fn number(nudge: &Nudge) -> Option<usize> {
    match nudge.place {
        Place::InSeries(number) => Some(number),
        Place::AfterEarlyLater(_) => None,
    }
}

/// The place in the series of the nudge that is next today, or of one more if none
/// is left.
pub(crate) fn next_number(state: &State, now: &Zoned) -> usize {
    let today = day_of(now);
    let left = left(state, today, now.time_zone());
    let mut ahead = left.iter().filter(|it| it.at > now.timestamp());
    if let Some(next) = ahead.find_map(|it| number(&it.nudge)) {
        return next;
    }
    after_sent(state, today).max(SERIES)
}

/// The place in the series after the last nudge that went out on `day`.
pub(crate) fn after_sent(state: &State, day: Date) -> usize {
    let sent = state.nudges.sent.iter();
    let of_day = sent.filter(|sent| sent.day == day);
    let after = of_day.filter_map(number).map(|number| number + 1).max();
    after.unwrap_or_default()
}

/// The nudges of `day` that didn't go out and wouldn't come after a later one that did, in
/// order. Their time can be over. None comes during a Workout.
fn left(state: &State, day: Date, zone: &TimeZone) -> Vec<Planned> {
    let mut left = series(state, day, zone);
    left.retain(|it| !state.nudges.is_over(it.nudge) && state.workouts.leave_free(it.at));
    left
}

/// All nudges of `day` as they are planned now, in order. None is in the silent hours.
fn series(state: &State, day: Date, zone: &TimeZone) -> Vec<Planned> {
    let Some(starts) = nudged_at(state, day) else {
        return Vec::new();
    };
    let mut series = match later_on(state, day) {
        Some(later) => after_later(state, day, starts, later, zone),
        None => around_time(state, day, starts, zone),
    };
    let silence = state.settings.silence;
    series.retain(|it| !silence.is_at(&it.at.to_zoned(zone.clone())));
    series
}

fn around_time(state: &State, day: Date, starts: Time, zone: &TimeZone) -> Vec<Planned> {
    let starts = on_day(day, starts);
    let planned =
        around(&state.settings)
            .into_iter()
            .enumerate()
            .filter_map(|(number, minutes)| {
                let at = starts.saturating_add(minutes.minutes());
                Some(Planned {
                    nudge: Nudge {
                        day,
                        place: Place::InSeries(number),
                    },
                    at: at.to_zoned(zone.clone()).ok()?.timestamp(),
                })
            });
    planned.collect()
}

/// Those that were still to come when the owner asked for Later, or one more if there
/// was none. After an early one, all of the day and one before them.
fn after_later(
    state: &State,
    day: Date,
    starts: Time,
    later: Later,
    zone: &TimeZone,
) -> Vec<Planned> {
    let mut at = later.back_at();
    let Some(first) = later.first_nudge else {
        let nudge = Nudge {
            day,
            place: Place::AfterEarlyLater(at),
        };
        let mut series = around_time(state, day, starts, zone);
        series.push(Planned { nudge, at });
        // Travelling moves the series, but not its end.
        series.sort_by_key(|it| it.at);
        return series;
    };
    let planned = (first..SERIES.max(first + 1)).map(|number| {
        let nudge = Nudge {
            day,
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
    let later = later_on(state, nudge.day);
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
        Place::InSeries(number) => match around(&state.settings).get(number) {
            _ if number + 1 >= SERIES => Message::NudgeLast,
            // The time it had in the series is over.
            _ if was_moved => Message::NudgeAfter,
            // It says that the time is still to come.
            Some(..0) if is_first_today => Message::NudgeFirst,
            Some(..0) => Message::NudgeBefore,
            Some(0..) | None => Message::NudgeAfter,
        },
    }
}

/// Not one with something of its own to say, whatever its place in the series.
fn carries_note(settings: &Settings, message: Message, nudge: Nudge) -> bool {
    let is_about_time = matches!(
        message,
        Message::NudgeBefore | Message::NudgeAfter | Message::NudgeLast | Message::NudgeComeback
    );
    let is_its_turn = WITH_NOTE.map(Place::InSeries).contains(&nudge.place);
    is_about_time && (is_its_turn || settings.note_in_every_nudge)
}

/// The Movement Time of `day`, as long as that wants nudges: they end here, and nowhere else, once
/// the owner has responded.
pub(crate) fn nudged_at(state: &State, day: Date) -> Option<Time> {
    days::time_on(state, day).filter(|_| wants_movement(state, day))
}
