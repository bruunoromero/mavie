//! A Vacation: until the day that the owner said, Mavie asks nothing and sends nothing.

use crate::{Screen, Situation, State, day_of, meal_push, screen, water_nudges};
use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{Date, DateTime},
};
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// How many days from today on Mavie suggests until the owner says which day they are back.
const SUGGESTED_DAYS: i64 = 7;

/// All of them, in order, and for good. None begins before the one before it is over.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Vacations(Vec<Vacation>);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Vacation {
    /// The day it began on.
    from: Date,
    /// The first day after it.
    back: Date,
    /// When the owner ended it early, by the phone's clock.
    #[serde(default)]
    ended: Option<DateTime>,
    /// Whether the owner did something on the day back that changed the situation. Whoever
    /// then takes it back isn't welcomed again.
    #[serde(default)]
    welcomed: bool,
}

/// Any day from tomorrow up to a year ahead can be the day back.
fn days_back(today: Date) -> RangeInclusive<Date> {
    today.saturating_add(1.day())..=today.saturating_add(1.year())
}

/// Begins one today, or changes the day back of the one that runs.
pub(crate) fn go(state: &mut State, back: Date, now: &Zoned) {
    let today = day_of(now);
    if !days_back(today).contains(&back) {
        return;
    }
    let vacations = &mut state.vacations.0;
    match vacations.last_mut().filter(|last| today < last.back) {
        Some(running) => {
            running.back = back;
            running.ended = None;
            running.welcomed = false;
        }
        None => vacations.push(Vacation {
            from: today,
            back,
            ended: None,
            welcomed: false,
        }),
    }
}

/// Makes today the day back. If it only began today, it never was.
pub(crate) fn end(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let vacations = &mut state.vacations.0;
    let Some(running) = vacations.last_mut().filter(|last| today < last.back) else {
        return;
    };
    // Travelling can bring back the day before.
    if today <= running.from {
        vacations.pop();
    } else {
        running.back = today;
        running.ended = Some(now.datetime());
        running.welcomed = false;
    }
    // A late alarm must not bring what went by meanwhile.
    if water_nudges::due_now(state, now).is_some() {
        state.water_nudges.forget_planned();
    }
    if meal_push::is_due(state, now) {
        state.meal_push.forget_planned();
    }
}

/// The day back, if `day` belongs to a Vacation. Only for today and the days after it: none can be
/// planned ahead, so a day before the last one began is there only because the owner travelled
/// since, and belongs to it too.
pub(crate) fn back_on(state: &State, day: Date) -> Option<Date> {
    let last = state.vacations.0.last()?;
    (day < last.back).then_some(last.back)
}

/// The same for whoever doesn't need to know until when.
pub(crate) fn is_on_vacation(state: &State, day: Date) -> bool {
    back_on(state, day).is_some()
}

/// The day back of the last one, whether or not it is over. Nothing before it counts any more.
pub(crate) fn last_back(state: &State) -> Option<Date> {
    Some(state.vacations.0.last()?.back)
}

/// The first day of the last one.
pub(crate) fn last_begin(state: &State) -> Option<Date> {
    Some(state.vacations.0.last()?.from)
}

/// Whether one of `days`, which are over, went by in one.
pub(crate) fn touches(state: &State, days: &RangeInclusive<Date>) -> bool {
    let mut all = state.vacations.0.iter();
    all.any(|it| it.from <= *days.end() && it.back > *days.start())
}

/// The next `count` days that can have pushes: from today on, or in a Vacation from the day back
/// on. Pushes are planned on these, or a Vacation that is longer than they look ahead would leave
/// them without an alarm.
pub(crate) fn days_to_plan(
    state: &State,
    count: usize,
    now: &Zoned,
) -> impl Iterator<Item = Date> + use<> {
    let today = day_of(now);
    let first = back_on(state, today).unwrap_or(today);
    first.series(1.day()).take(count)
}

/// Whether what was planned for `day` at that time stays planned, although nothing is sent then. On
/// the day that a Vacation begins, the owner may turn it off again, and what waited for a Later
/// couldn't be planned anew.
pub(crate) fn keeps_plan(state: &State, day: Date, at: Timestamp, now: &Zoned) -> bool {
    let today = day_of(now);
    is_on_vacation(state, today) && day == today && at > now.timestamp()
}

/// When the owner ended the last one early, by the phone's clock.
pub(crate) fn ended_at(state: &State) -> Option<DateTime> {
    state.vacations.0.last()?.ended
}

/// Whether the owner is still to be welcomed on `today`.
pub(crate) fn welcomes_on(state: &State, today: Date) -> bool {
    let last = state.vacations.0.last();
    last.is_some_and(|last| last.back == today && !last.welcomed)
}

/// The situation that welcomes the owner today, if there still is one. Whoever changes the state
/// asks for it before, and hands it to [`end_welcome`] after.
pub(crate) fn situation_to_welcome(state: &State, now: &Zoned) -> Option<Situation> {
    welcomes_on(state, day_of(now)).then(|| screen(state, now).situation(now))
}

/// The welcome is over once the situation is another one than `before`.
pub(crate) fn end_welcome(state: &mut State, before: Option<Situation>, now: &Zoned) {
    let after = situation_to_welcome(state, now);
    // Without one now, another Vacation has begun.
    let has_changed = before.zip(after).is_some_and(|(it, now)| it != now);
    if let Some(last) = state.vacations.0.last_mut().filter(|_| has_changed) {
        last.welcomed = true;
    }
}

impl Screen {
    /// Whether Mavie says first of all that it is good to have the owner back from a Vacation, in
    /// place of the title that the situation has otherwise.
    pub fn welcomes_back(&self, now: &Zoned) -> bool {
        let has_room = matches!(
            self.situation(now),
            Situation::Question | Situation::OfficeDay | Situation::HomeDay
        );
        self.is_welcome && has_room
    }

    /// Whether today belongs to a Vacation, also while a check-in matters more.
    pub fn is_on_vacation(&self) -> bool {
        self.back_on.is_some()
    }

    /// What can be the day back.
    pub fn days_back(&self) -> RangeInclusive<Date> {
        days_back(self.day)
    }

    /// The day back that the owner set, or else the one that Mavie suggests.
    pub fn day_back(&self) -> Date {
        let suggested = self.day.saturating_add(SUGGESTED_DAYS.days());
        self.back_on.unwrap_or(suggested)
    }
}
