//! The push that comes as soon as silence ends: that of a Comeback, and in an Absence the Weekly
//! Message.

use crate::{
    Message, Page, Push, State, absence, comeback, day_of, days, later, timestamp, vacation,
    wants_movement, wordings,
};
use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How far to look for the next day with one. In an Absence that is at most a week after the last
/// one, then up to a week until the only Movement Day of a week, and one more if that one was
/// freed.
const DAYS_TO_SEARCH: usize = 22;
/// The least number of days from one Weekly Message to the next.
const WEEK: i64 = 7;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct MorningPush {
    /// When the next one goes out.
    planned: Option<Timestamp>,
    /// The last day that got one.
    last_sent: Option<Date>,
    /// The last day that got a Weekly Message.
    last_weekly: Option<Date>,
}

impl MorningPush {
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.planned
    }
}

/// Plans the next push again, because anything may have changed whether there is one. A
/// push whose time has come is left for its alarm. Any other time is in the future, so that
/// nothing is sent at once when a day becomes a Movement Day after the time for it.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    if due(state, now).is_some() {
        return;
    }
    state.morning_push.planned = vacation::days_to_plan(state, DAYS_TO_SEARCH, now)
        .filter(|day| message(state, *day).is_some())
        .filter_map(|day| timestamp(day, state.settings.silence.until, now))
        .find(|time| *time > now.timestamp() && state.workouts.leave_free(*time));
}

/// Returns the push if it is due. Its day then has one, so asking again can't send it twice.
pub(crate) fn take_due(state: &mut State, now: &Zoned) -> Option<Push> {
    let (message, useful_for) = due(state, now)?;
    let today = day_of(now);
    state.morning_push.last_sent = Some(today);
    if message == Message::Weekly {
        state.morning_push.last_weekly = Some(today);
        comeback::take_note(state, today);
    }
    let push = Push {
        message,
        wording: wordings::FIRST,
        opens: Page::Home,
        useful_for,
        note: comeback::note_in_push(state, today),
    };
    Some(push.only_before(state.settings.silence, now))
}

/// The push whose time has come, and how long it is still worth sending. That of a Comeback
/// is until the first Nudge of the day, and the Weekly Message all day.
fn due(state: &State, now: &Zoned) -> Option<(Message, Duration)> {
    let planned = state.morning_push.planned?;
    let is_kept_away = state.settings.silence.is_at(now) || !state.workouts.leave_free(planned);
    if planned > now.timestamp() || is_kept_away {
        return None;
    }
    let today = day_of(now);
    let message = message(state, today)?;
    if message == Message::Weekly {
        return Some((message, state.settings.silence.begins_in(now)));
    }
    let first_nudge = state.settings.nudged_from(days::time_on(state, today)?);
    let begins = timestamp(today, first_nudge, now)?;
    let left = Duration::try_from(begins.duration_since(now.timestamp())).ok()?;
    (!left.is_zero()).then_some((message, left))
}

/// What the push of `day` says, if one is still to come.
fn message(state: &State, day: Date) -> Option<Message> {
    if is_weekly_due(state, day) {
        Some(Message::Weekly)
    } else {
        is_open(state, day).then_some(Message::Comeback)
    }
}

/// On a Movement Day, because the home it opens then offers something tiny. On any as long as the
/// owner hasn't said which those are.
fn is_weekly_due(state: &State, day: Date) -> bool {
    let last = state.morning_push.last_weekly;
    absence::is_absent(state, day)
        && (days::time_on(state, day).is_some() || !state.knows_week)
        && last.is_none_or(|last| day >= last.saturating_add(WEEK.days()))
}

/// Whether `day` has a Comeback that no push told of yet. Whoever
/// asked for Later already said that they will move.
fn is_open(state: &State, day: Date) -> bool {
    wants_movement(state, day)
        && comeback::is_due(state, day)
        && later::later_on(state, day).is_none()
        && state.morning_push.last_sent.is_none_or(|last| day > last)
}
