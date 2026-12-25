//! The push that brings the question of a Home Day, or its Comeback. In an Absence, the Weekly
//! Message goes out in its place.

use crate::{
    DayKind, Message, Page, Push, SILENT_UNTIL, State, absence, answer_on, comeback, day_of,
    is_silent, launch_sequence::is_at_second_step, meeting, unanswered_slot, until_silence,
    wants_movement, wordings,
};
use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How far to look for the next Home Day. The owner can only flip the days of one week, and
/// the week after that has some.
const DAYS_TO_SEARCH: usize = 14;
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
    state.morning_push.planned = day_of(now)
        .series(1.day())
        .take(DAYS_TO_SEARCH)
        .filter(|day| message(state, *day).is_some())
        .filter_map(|day| {
            let time = day.to_datetime(SILENT_UNTIL);
            Some(time.to_zoned(now.time_zone().clone()).ok()?.timestamp())
        })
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
    Some(push.only_before_silence(now))
}

/// The push whose time has come, and how long it is still worth sending. The question is until
/// the Launch Sequence begins that the day goes by without an answer, and the Weekly Message all
/// day.
fn due(state: &State, now: &Zoned) -> Option<(Message, Duration)> {
    let planned = state.morning_push.planned?;
    if planned > now.timestamp() || is_silent(now) {
        return None;
    }
    let today = day_of(now);
    let message = message(state, today)?;
    if message == Message::Weekly {
        return Some((message, until_silence(now)));
    }
    let sequence = today.to_datetime(unanswered_slot(state, today)?.nudged_from());
    let begins = sequence.to_zoned(now.time_zone().clone()).ok()?;
    let left = Duration::try_from(begins.duration_since(now)).ok()?;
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

/// On a Home Day, because the home it opens then offers something tiny.
fn is_weekly_due(state: &State, day: Date) -> bool {
    let last = state.morning_push.last_weekly;
    absence::is_absent(state, day)
        && state.days.kind(day) == DayKind::Home
        && last.is_none_or(|last| day >= last.saturating_add(WEEK.days()))
}

/// Whether there is something to ask about `day` that no push asked yet. Whoever is at the
/// second step, or told about a meeting, already said that they will move.
fn is_open(state: &State, day: Date) -> bool {
    wants_movement(state, day)
        && answer_on(state, day).is_none()
        && !is_at_second_step(state, day)
        && meeting::slot_on(state, day).is_none()
        && state.morning_push.last_sent.is_none_or(|last| day > last)
}
