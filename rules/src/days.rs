//! When the owner moves: the time that each weekday has, what they said about single dates, and so
//! what any day is.

use crate::{Conflict, Screen, State, day_of, on_day, settings};
use jiff::{
    ToSpan, Zoned,
    civil::{Date, Time, time},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many days after today the owner sees, and can change, beside today.
const DAYS_AHEAD: i64 = 7;
/// What Mavie suggests until the owner says when they move.
const SUGGESTED_DAYS: [Weekday; 3] = [Weekday::Monday, Weekday::Wednesday, Weekday::Friday];
const SUGGESTED_TIME: Time = time(18, 0, 0, 0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    pub fn of(day: Date) -> Self {
        Self::ALL[day.weekday().to_monday_zero_offset() as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Planned {
    At(Time),
    /// With the time that it had, which it gets back once it is switched on again.
    Free(Option<Time>),
}

/// The Movement Time of each weekday that has one, as long as the owner says nothing else about a
/// date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Week([Planned; 7]);

impl Default for Week {
    fn default() -> Self {
        Self::suggested(SUGGESTED_TIME)
    }
}

impl Week {
    const FREE: Self = Self([Planned::Free(None); 7]);

    /// The days that Mavie suggests, all at this time.
    pub(crate) fn suggested(at: Time) -> Self {
        let mut week = Self::FREE;
        for day in SUGGESTED_DAYS {
            week.set(day, Some(at));
        }
        week
    }

    /// `None` if it is no Movement Day.
    pub fn time(&self, weekday: Weekday) -> Option<Time> {
        match self.0[weekday as usize] {
            Planned::At(at) => Some(at),
            Planned::Free(_) => None,
        }
    }

    /// The time that it has or had, or else the one that most others have.
    pub(crate) fn time_if_on(&self, weekday: Weekday) -> Time {
        let common = || {
            let times = self.times();
            let count = |at: &Time| times.iter().filter(|it| *it == at).count();
            times.iter().copied().max_by_key(count)
        };
        let (Planned::At(own) | Planned::Free(Some(own))) = self.0[weekday as usize] else {
            return common().unwrap_or(SUGGESTED_TIME);
        };
        own
    }

    /// Those of all Movement Days, from Monday on.
    pub(crate) fn times(&self) -> Vec<Time> {
        let all = Weekday::ALL.into_iter();
        all.filter_map(|weekday| self.time(weekday)).collect()
    }

    pub(crate) fn set(&mut self, weekday: Weekday, at: Option<Time>) {
        let planned = &mut self.0[weekday as usize];
        *planned = match (at, *planned) {
            (Some(at), _) => Planned::At(at),
            (None, Planned::At(was)) => Planned::Free(Some(was)),
            (None, free) => free,
        };
    }
}

/// One of the days that the owner can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedDay {
    pub day: Date,
    /// When Mavie calls. `None` on a free day.
    pub time: Option<Time>,
    /// The same as long as the owner says nothing about this date.
    pub usual: Option<Time>,
}

impl PlannedDay {
    /// Whether the owner said something else about it than about its weekday.
    pub fn is_different(&self) -> bool {
        self.time != self.usual
    }

    /// What the owner makes of it.
    pub fn with(self, to: DayChange) -> Self {
        let time = match to {
            DayChange::At(at) => Some(settings::whole_minute(at)),
            DayChange::Free => None,
            DayChange::Normal => self.usual,
        };
        Self { time, ..self }
    }
}

/// What the owner can make of one date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayChange {
    At(Time),
    /// No Movement Day. "Not today" is [`Action::Skip`](crate::Action::Skip) instead.
    Free,
    /// What its weekday is.
    Normal,
}

/// What the owner said about single dates, where that wasn't what the weekday is anyway. It stays
/// when the week changes, also if the weekday becomes the same.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Exceptions(BTreeMap<Date, Option<Time>>);

/// What the weekdays were before the owner changed them, by the day from which they no longer
/// were. So the past stays as it was.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct WeeksBefore(BTreeMap<Date, Week>);

/// The times that a day had by its weekday before the owner changed that on the same day, the last
/// one at the end. It gets one back with its weekday, also if it is over by then.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct HadToday {
    day: Date,
    times: Vec<Time>,
}

/// When the owner moves on `day`, or `None` if it is no Movement Day. Nothing else may say so.
pub(crate) fn time_on(state: &State, day: Date) -> Option<Time> {
    let said = state.exceptions.0.get(&day).copied();
    said.unwrap_or_else(|| usual(state, day))
}

/// The same without what the owner said about that date.
fn usual(state: &State, day: Date) -> Option<Time> {
    if !state.knows_week {
        return None;
    }
    let mut changed_later = state.weeks_before.0.range(day.saturating_add(1.day())..);
    let week = changed_later
        .next()
        .map_or(&state.settings.week, |(_, before)| before);
    week.time(Weekday::of(day))
}

/// The days that the owner can change, in order: today and the next seven.
pub(crate) fn changeable(state: &State, today: Date) -> Vec<PlannedDay> {
    let days = today.series(1.day()).take(DAYS_AHEAD as usize + 1);
    days.map(|day| planned(state, day)).collect()
}

fn planned(state: &State, day: Date) -> PlannedDay {
    PlannedDay {
        day,
        time: time_on(state, day),
        usual: usual(state, day),
    }
}

/// Changes nothing for a day that the owner can't change today, or with a time that can't be. One
/// that is over by now was still ahead when they tapped it.
pub(crate) fn set(state: &mut State, day: Date, to: DayChange, now: &Zoned) {
    let today = day_of(now);
    let is_changeable = (today..=today.saturating_add(DAYS_AHEAD.days())).contains(&day);
    if !state.knows_week || !is_changeable {
        return;
    }
    let wanted = planned(state, day).with(to);
    let time = wanted.time;
    if time.is_some_and(|at| state.settings.clash_on(at, day == today).is_some()) {
        return;
    }
    changing_today(state, now, |state| {
        if wanted.is_different() {
            state.exceptions.0.insert(day, time);
        } else {
            state.exceptions.0.remove(&day);
        }
    });
    if day == today && time.is_some() {
        state.skips.set(today, false, now);
    }
}

/// Changes what the weekdays are from now on.
pub(crate) fn change_week(state: &mut State, new: Week, now: &Zoned) {
    let today = day_of(now);
    let had = state.had_today.take().filter(|it| it.day == today);
    let mut times = had.map(|it| it.times).unwrap_or_default();
    if let Some(at) = usual(state, today) {
        times.retain(|it| *it != at);
        times.push(at);
    }
    let wanted = new.time(Weekday::of(today));
    let had = wanted.filter(|at| times.contains(at));
    let had = had.or(times.last().copied());
    changing_today(state, now, |state| {
        let was = std::mem::replace(&mut state.settings.week, new);
        if state.knows_week {
            keep_before(state, was, had, now);
        }
    });
    state.had_today = Some(HadToday { day: today, times });
}

/// The owner said that the week is as in the settings. No day before that was a Movement Day, so
/// none counts for a Lapse.
pub(crate) fn learn_week(state: &mut State, now: &Zoned) {
    if !state.knows_week {
        changing_today(state, now, |state| {
            state.knows_week = true;
            keep_before(state, Week::FREE, None, now);
        });
    }
}

/// Keeps what the week `was` until now. Today also keeps the time it `had` if its new one is over
/// already: nobody could go by that any more.
fn keep_before(state: &mut State, was: Week, had: Option<Time>, now: &Zoned) {
    let today = day_of(now);
    let new = state.settings.week.time(Weekday::of(today));
    let before = &mut state.weeks_before.0;
    // There are later ones also for an owner who travelled back to the day before.
    let mut since = before.split_off(&today);
    if new.is_some_and(|at| !is_ahead(today, at, now)) {
        let tomorrow = today.saturating_add(1.day());
        let mut of_today = since.remove(&tomorrow).unwrap_or(was);
        of_today.set(Weekday::of(today), had);
        before.extend(since.remove(&today).map(|it| (today, it)));
        before.insert(tomorrow, of_today);
    } else {
        before.insert(today, since.into_values().next().unwrap_or(was));
    }
}

/// If today's time went by without the owner, it is a free day.
pub(crate) fn leave_out_past(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if time_on(state, today).is_some_and(|at| !is_ahead(today, at, now)) {
        changing_today(state, now, |state| {
            state.exceptions.0.insert(today, None);
        });
    }
}

/// With another time, today begins anew: its Nudges come as if none had, and a Later ends.
fn changing_today(state: &mut State, now: &Zoned, change: impl FnOnce(&mut State)) {
    let today = day_of(now);
    let was = time_on(state, today);
    change(state);
    if time_on(state, today) != was {
        state.nudges.begin_anew(today);
        state.later = None;
    }
}

pub(crate) fn is_ahead(day: Date, at: Time, now: &Zoned) -> bool {
    on_day(day, at) > now.datetime()
}

impl Screen {
    /// What today is.
    pub fn today(&self) -> Option<&PlannedDay> {
        self.days.iter().find(|it| it.day == self.day)
    }

    /// When the owner moves today. `None` on a free day.
    pub fn time(&self) -> Option<Time> {
        self.today()?.time
    }

    /// The next seven days, from tomorrow on. None as long as the owner has to say when they move.
    pub fn coming_days(&self) -> &[PlannedDay] {
        let coming = self.days.get(1..).filter(|_| !self.asks_for_week);
        coming.unwrap_or_default()
    }

    /// Why `day`, which is today or one of [`Screen::coming_days`], can't have that time, if it
    /// can't.
    pub fn day_conflict(&self, day: Date, at: Time, now: &Zoned) -> Option<Conflict<Time>> {
        let clash = |at: Time| {
            let is_today = day == self.day;
            let is_past = is_today && !is_ahead(day, at, now);
            let clash = self.settings.clash_on(at, is_today);
            clash.or(is_past.then_some(crate::Clash::Past))
        };
        Some(Conflict {
            clash: clash(at)?,
            instead: settings::times_near(at).find(|at| clash(*at).is_none()),
        })
    }

    /// The time to begin with where the owner picks one for `day`. `None` if none is left today,
    /// and then there is nothing to offer.
    pub fn suggested_time(&self, day: Date, now: &Zoned) -> Option<Time> {
        let planned = self.days.iter().find(|it| it.day == day)?;
        let of_week = || self.settings.week.time_if_on(Weekday::of(day));
        let at = planned.time.or(planned.usual).unwrap_or_else(of_week);
        match self.day_conflict(day, at, now) {
            Some(conflict) => conflict.instead,
            None => Some(at),
        }
    }

    /// What the switch of one of [`Screen::coming_days`] does.
    pub fn switch_day(&self, planned: &PlannedDay, now: &Zoned) -> DayChange {
        if planned.time.is_some() {
            DayChange::Free
        } else if planned.usual.is_some() {
            DayChange::Normal
        } else {
            let at = self.suggested_time(planned.day, now);
            at.map_or(DayChange::Normal, DayChange::At)
        }
    }

    pub(crate) fn lacks_day(&self, day: Date, to: DayChange) -> bool {
        let Some(planned) = self.days.iter().find(|it| it.day == day) else {
            return false;
        };
        let is_skipped = self.skipped && day == self.day;
        planned.with(to) != *planned || (is_skipped && matches!(to, DayChange::At(_)))
    }
}
