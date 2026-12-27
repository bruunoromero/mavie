//! The push that brings the question of a Home Day, or its Comeback. In an Absence, the Weekly
//! Message goes out in its place.

use crate::{
    DayKind, Message, Page, Push, State, absence, answer_on, comeback, day_of, days, later,
    launch_sequence::is_at_second_step, timestamp, unanswered_slot, vacation, wants_movement,
    wordings,
};
use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How far to look for the next day with one. In an Absence that is at most a week after the last
/// one, then up to a week until the only Home Day of a week, and one more if that one was flipped.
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

/// Plans the next push again, because anything may have changed what to ask and where. A
/// push whose time has come is left for its alarm. Any other time is in the future, so that a
/// day can't be asked about at once when it becomes a Home Day after the time for it.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    if due(state, now).is_some() {
        return;
    }
    state.morning_push.planned = vacation::first_day_there(state, day_of(now))
        .series(1.day())
        .take(DAYS_TO_SEARCH)
        .filter(|day| message(state, *day).is_some())
        .filter_map(|day| timestamp(day, state.settings.silence.until, now))
        .find(|time| *time > now.timestamp());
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
    let note = match message {
        Message::Question => None,
        _ => comeback::note_in_push(state, today),
    };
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

/// The push whose time has come, and how long it is still worth sending. The question is until
/// the Launch Sequence begins that the day goes by without an answer, and the Weekly Message all
/// day.
fn due(state: &State, now: &Zoned) -> Option<(Message, Duration)> {
    let planned = state.morning_push.planned?;
    if planned > now.timestamp() || state.settings.silence.is_at(now) {
        return None;
    }
    let today = day_of(now);
    let message = message(state, today)?;
    if message == Message::Weekly {
        return Some((message, state.settings.silence.begins_in(now)));
    }
    let sequence = state.settings.nudged_from(unanswered_slot(state, today)?);
    let begins = timestamp(today, sequence, now)?;
    let left = Duration::try_from(begins.duration_since(now.timestamp())).ok()?;
    (!left.is_zero()).then_some((message, left))
}

/// What the push of `day` says, if one is still to come.
fn message(state: &State, day: Date) -> Option<Message> {
    if is_weekly_due(state, day) {
        Some(Message::Weekly)
    } else if !is_open(state, day) {
        None
    } else if comeback::is_due(state, day) {
        Some(Message::Comeback)
    } else {
        Some(Message::Question)
    }
}

/// On a Home Day, because the home it opens then offers something tiny. If no week has one, on any.
fn is_weekly_due(state: &State, day: Date) -> bool {
    let last = state.morning_push.last_weekly;
    absence::is_absent(state, day)
        && !vacation::is_away(state, day)
        && (days::kind(state, day) == DayKind::Home || !state.settings.home_weekdays.has_any())
        && last.is_none_or(|last| day >= last.saturating_add(WEEK.days()))
}

/// Whether there is something to ask about `day` that no push asked yet. Whoever is at the
/// second step, or asked for Later, already said that they will move.
fn is_open(state: &State, day: Date) -> bool {
    wants_movement(state, day)
        && answer_on(state, day).is_none()
        && !is_at_second_step(state, day)
        && later::slot_on(state, day).is_none()
        && state.morning_push.last_sent.is_none_or(|last| day > last)
}
