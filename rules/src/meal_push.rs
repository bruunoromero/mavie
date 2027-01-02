//! The push that asks about the owner's meals, once a day.

use crate::{Message, Page, Push, State, day_of, giving_way, timestamp, vacation, wordings};
use jiff::{Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// How far to look for the next day that gets one. An answer or travelling keep only
/// today or a day next to it from having one. An Absence keeps all days from it, but only until the
/// owner uses the app, and then it is planned again.
const DAYS_TO_SEARCH: usize = 4;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct MealPush {
    /// The next one.
    planned: Option<Planned>,
    /// The one that new silent hours left no time for, until the owner puts them back.
    silenced: Option<Planned>,
    /// The last day that got one.
    last_sent: Option<Date>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Planned {
    /// The day it asks about.
    day: Date,
    at: Timestamp,
}

impl MealPush {
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.planned.map(|planned| planned.at)
    }

    /// Forgets the next one, which is then planned anew.
    pub(crate) fn forget_planned(&mut self) {
        self.planned = None;
    }
}

/// Call it once the silent hours have changed. One that waits past its usual time couldn't be
/// planned again from the settings alone, so whoever puts them back would lose it.
pub(crate) fn follow_silence(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let todays = |it: Option<Planned>| it.filter(|it| it.day == today);
    let silenced = todays(state.meal_push.silenced.take());
    if let Some(waited) = todays(state.meal_push.planned).or(silenced) {
        state.meal_push.planned = Some(waited);
        if !is_due(state, now) && time_on(state, today, now).is_none() {
            state.meal_push.silenced = Some(waited);
        }
    }
}

/// Call it once the time to ask has changed. In a Vacation, today's stays planned as it was, and
/// whoever then turns that off would still be asked at the time from before. Apart from that, one
/// whose new time is over still waits for Movement, as if it had always had that time.
pub(crate) fn follow_time(state: &mut State, now: &Zoned) {
    let Some(planned) = state.meal_push.planned else {
        return;
    };
    let at = if is_kept(state, planned, now) {
        time_on(state, planned.day, now)
    } else {
        timestamp(planned.day, state.settings.meals_at, now)
            .map(|at| giving_way::first_free(state, planned.day, at.max(now.timestamp()), now))
            .filter(|at| *at > now.timestamp())
    };
    if let Some(at) = at {
        state.meal_push.planned = Some(Planned { at, ..planned });
    }
}

/// Whether a Vacation leaves it planned.
fn is_kept(state: &State, it: Planned, now: &Zoned) -> bool {
    vacation::keeps_plan(state, it.day, it.at, now)
}

/// Plans the next one again, because anything may have changed whether and when to ask. One whose
/// time has come is left for its alarm. Any other time is in the future.
pub(crate) fn plan(state: &mut State, now: &Zoned) {
    let is_kept = |it: Planned| is_kept(state, it, now);
    if is_due(state, now) || state.meal_push.planned.is_some_and(is_kept) {
        return;
    }
    state.meal_push.planned = vacation::days_to_plan(state, DAYS_TO_SEARCH, now)
        .filter(|day| is_open(state, *day))
        .find_map(|day| {
            let at = time_on(state, day, now)?;
            Some(Planned { day, at })
        });
}

/// Returns the push if it is due. Its day then had one, so asking again can't send it twice.
pub(crate) fn take_due(state: &mut State, now: &Zoned) -> Option<Push> {
    if !is_due(state, now) {
        return None;
    }
    state.meal_push.last_sent = Some(day_of(now));
    let silence = state.settings.silence;
    let push = Push {
        message: Message::Meals,
        wording: wordings::FIRST,
        opens: Page::Meals,
        useful_for: silence.begins_in(now),
        note: None,
    };
    Some(push.only_before(silence, now))
}

/// Whether its time has come and nothing keeps it. After a late alarm something else can than at
/// the time it was planned for, and travelling can have made it too early again.
pub(crate) fn is_due(state: &State, now: &Zoned) -> bool {
    let today = day_of(now);
    let has_come = |it: Planned| it.day == today && it.at <= now.timestamp();
    let asks_at = timestamp(today, state.settings.meals_at, now);
    state.meal_push.planned.is_some_and(has_come)
        && asks_at.is_some_and(|at| at <= now.timestamp())
        && !state.settings.silence.is_at(now)
        && is_open(state, today)
        && giving_way::first_free(state, today, now.timestamp(), now) == now.timestamp()
}

/// Whether `day` still wants the question.
fn is_open(state: &State, day: Date) -> bool {
    let is_sent = state.meal_push.last_sent.is_some_and(|last| day <= last);
    !is_sent && state.meals.on(day).is_none() && !giving_way::gets_none(state, day)
}

/// When `day` is asked about, if that is still ahead and before the silent hours.
fn time_on(state: &State, day: Date, now: &Zoned) -> Option<Timestamp> {
    let is_ahead = |at: &Timestamp| *at > now.timestamp();
    let free = |at| giving_way::first_free(state, day, at, now);
    let usual = timestamp(day, state.settings.meals_at, now)
        .map(free)
        .filter(is_ahead);
    // What it waited for can be gone once its usual time is over. It still comes then.
    let waited = || {
        let planned = state.meal_push.planned.filter(|it| it.day == day)?;
        Some(free(planned.at.max(now.timestamp()))).filter(is_ahead)
    };
    let silence = state.settings.silence.begins(day, now)?;
    usual.or_else(waited).filter(|at| *at < silence)
}
