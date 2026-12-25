//! The push that brings the question of a Home Day, or its Comeback.

use crate::{
    Message, Page, Push, SILENT_UNTIL, State, answer_on, comeback, day_of, is_silent,
    unanswered_slot, wants_movement,
};
use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How far to look for the next Home Day. The owner can only flip the days of one week, and
/// the week after that has some.
const DAYS_TO_SEARCH: usize = 14;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct MorningPush {
    /// When the next one goes out.
    planned: Option<Timestamp>,
    /// The last day that got one.
    last_sent: Option<Date>,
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
    let is_due = state
        .morning_push
        .planned
        .is_some_and(|at| at <= now.timestamp());
    if is_due && useful_for(state, now).is_some() {
        return;
    }
    state.morning_push.planned = day_of(now)
        .series(1.day())
        .take(DAYS_TO_SEARCH)
        .filter(|day| is_open(state, *day))
        .filter_map(|day| {
            let time = day.to_datetime(SILENT_UNTIL);
            Some(time.to_zoned(now.time_zone().clone()).ok()?.timestamp())
        })
        .find(|time| *time > now.timestamp());
}

/// Returns the push if it is due. Its time is then over, so asking again can't send it twice.
pub(crate) fn take_due(state: &mut State, now: &Zoned) -> Option<Push> {
    let planned = &mut state.morning_push.planned;
    planned.take_if(|at| *at <= now.timestamp())?;
    let useful_for = useful_for(state, now)?;
    let today = day_of(now);
    state.morning_push.last_sent = Some(today);
    let (message, note) = if comeback::is_due(state, today) {
        (Message::Comeback, comeback::note_in_push(state, today))
    } else {
        (Message::Question, None)
    };
    let push = Push {
        message,
        opens: Page::Home,
        useful_for,
        test_push: None,
        note,
    };
    Some(push.only_before_silence(now))
}

/// How long today's question is still worth asking: until the Launch
/// Sequence begins that the day goes by without an answer. `None` if it isn't at all.
fn useful_for(state: &State, now: &Zoned) -> Option<Duration> {
    let today = day_of(now);
    if is_silent(now) || !is_open(state, today) {
        return None;
    }
    let sequence = today.to_datetime(unanswered_slot(state, today)?.nudged_from());
    let begins = sequence.to_zoned(now.time_zone().clone()).ok()?;
    let left = Duration::try_from(begins.duration_since(now)).ok()?;
    (!left.is_zero()).then_some(left)
}

/// Whether there is something to ask about `day` that no push asked yet.
fn is_open(state: &State, day: Date) -> bool {
    wants_movement(state, day)
        && answer_on(state, day).is_none()
        && state.morning_push.last_sent.is_none_or(|last| day > last)
}
