//! What the owner can set, which of it goes together, and what follows from a change.

use crate::{
    PlannedDay, Screen, State, WaterTime, Week, Weekday,
    clock::{MINUTES_OF_DAY, Silence, minutes_into_day},
    day_of, days, giving_way, later, meal_push, nudges, water_nudges,
};
use jiff::{
    SignedDuration, Zoned,
    civil::{Date, Time, time},
};
use serde::{Deserialize, Serialize};
use std::{mem::discriminant, ops::RangeInclusive};

/// How many minutes before the Movement Time the first Nudge can come.
const FIRST_NUDGES: [u8; 4] = [10, 15, 20, 30];
const WATER_TARGETS: RangeInclusive<u8> = 1..=6;
const BOTTLE_SIZES: RangeInclusive<u16> = 100..=3000;
/// The least time from the last Nudge for Water to the Meal Question, in minutes.
const AN_HOUR: i64 = 60;
/// Mavie sleeps until the sky of the morning, so silence lasts that long at least.
const SILENT_AT_LEAST_UNTIL: Time = time(5, 0, 0, 0);
/// The least time from the push of a Comeback, which comes when silence ends, to the first Nudge,
/// in minutes. Otherwise it would be worth nothing any more, or its alarm would come too late.
const COMEBACK_STANDS: i64 = 15;

/// When the owner can get a Nudge for Water.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WaterTimes {
    midday: Time,
    afternoon: Time,
    evening: Time,
}

impl Default for WaterTimes {
    fn default() -> Self {
        Self {
            midday: time(13, 0, 0, 0),
            afternoon: time(17, 0, 0, 0),
            evening: time(21, 0, 0, 0),
        }
    }
}

impl WaterTimes {
    pub fn of(&self, which: WaterTime) -> Time {
        match which {
            WaterTime::Midday => self.midday,
            WaterTime::Afternoon => self.afternoon,
            WaterTime::Evening => self.evening,
        }
    }

    fn of_mut(&mut self, which: WaterTime) -> &mut Time {
        match which {
            WaterTime::Midday => &mut self.midday,
            WaterTime::Afternoon => &mut self.afternoon,
            WaterTime::Evening => &mut self.evening,
        }
    }
}

/// What holds now, whether the owner set it or not. All of it goes together at any time. As it is
/// stored, the rules of [`State`] hold for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// From today on, as long as the owner says nothing else about a date. What it was before is
    /// kept apart (`State::weeks_before`).
    pub week: Week,
    /// How many minutes before the Movement Time the first Nudge comes.
    pub first_nudge: u8,
    pub water_target: u8,
    pub bottle_ml: u16,
    pub water_times: WaterTimes,
    /// When the push with the Meal Question comes.
    pub meals_at: Time,
    pub silence: Silence,
    /// Whether every Nudge for Movement that can carry one of the owner's notes does, and not only
    /// every second.
    pub note_in_every_nudge: bool,
    /// Whether the Host learns that something happened ([`UsageEvent`](crate::UsageEvent)).
    pub measures_use: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            week: Week::default(),
            first_nudge: 15,
            water_target: 2,
            bottle_ml: 890,
            water_times: WaterTimes::default(),
            meals_at: time(22, 0, 0, 0),
            silence: Silence::default(),
            note_in_every_nudge: false,
            measures_use: true,
        }
    }
}

impl Settings {
    /// What the welcome suggests: common times, and not those of whoever Mavie was first made for,
    /// which stay the default of what is stored without them.
    pub(crate) fn of_new_owner() -> Self {
        Self {
            water_target: 4,
            bottle_ml: 500,
            water_times: WaterTimes {
                evening: time(20, 0, 0, 0),
                ..WaterTimes::default()
            },
            meals_at: time(21, 0, 0, 0),
            silence: Silence {
                from: time(22, 0, 0, 0),
                until: time(7, 0, 0, 0),
            },
            ..Self::default()
        }
    }
}

/// One change of the [`Settings`]. It names the wanted value, so that repeating it changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    /// How many minutes before the Movement Time the first Nudge comes: one of
    /// [`Settings::first_nudges`].
    FirstNudge(u8),
    /// The Movement Time of that day of each week from now on, or `None` if it is no Movement Day.
    /// A date about which the owner said something else stays as they said.
    Weekday {
        weekday: Weekday,
        at: Option<Time>,
    },
    /// Bottles a day.
    WaterTarget(u8),
    BottleMl(u16),
    WaterTime {
        which: WaterTime,
        at: Time,
    },
    MealsAt(Time),
    SilentFrom(Time),
    SilentUntil(Time),
    /// See [`Settings::note_in_every_nudge`].
    NoteInEveryNudge(bool),
    /// See [`Settings::measures_use`].
    MeasuresUse(bool),
}

impl Setting {
    /// The time of day that it names, if it is one.
    pub fn time(self) -> Option<Time> {
        match self {
            Self::Weekday { at, .. } => at,
            Self::WaterTime { at, .. }
            | Self::MealsAt(at)
            | Self::SilentFrom(at)
            | Self::SilentUntil(at) => Some(at),
            Self::FirstNudge(_)
            | Self::WaterTarget(_)
            | Self::BottleMl(_)
            | Self::NoteInEveryNudge(_)
            | Self::MeasuresUse(_) => None,
        }
    }

    /// Whether both change the same thing, whatever to.
    pub fn is_about_same(self, other: Self) -> bool {
        match (self, other) {
            (Self::WaterTime { which, .. }, Self::WaterTime { which: other, .. }) => which == other,
            (Self::Weekday { weekday, .. }, Self::Weekday { weekday: other, .. }) => {
                weekday == other
            }
            _ => discriminant(&self) == discriminant(&other),
        }
    }
}

/// Why something can't be set as the owner wants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clash {
    /// There is no such value.
    OutOfRange,
    /// Mavie is still silent at that time.
    StillSilent,
    /// Mavie is silent again by then.
    SilentAgain,
    /// Its first Nudge would come while Mavie is still silent.
    CallsTooEarly,
    /// Its first Nudge would leave no room for the push of a Comeback, which comes as soon as
    /// silence ends.
    CallsTooSoon,
    /// Its last Nudge would come once Mavie is silent again.
    CallsTooLate,
    /// It is the last Movement Day of the week.
    LastDay,
    /// That time of today is over.
    Past,
    /// The Nudges for Water would come in another order.
    WaterOutOfOrder,
    /// The Meal Question would come less than an hour after the last Nudge for Water.
    MealsTooSoon,
    /// The Meal Question would wait for the Nudges for Movement until Mavie is silent again.
    HoldsUpMeals,
    /// The silent hours would leave out some of the night.
    LeavesOutNight,
    /// The silent hours would cover something that Mavie has to say.
    Silences,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict<T = Setting> {
    pub clash: Clash,
    /// The nearest value that works, preferably a round one. `None` if that is the one it has, or
    /// if there is none.
    pub instead: Option<T>,
}

/// The times of single dates that aren't what the settings say and that are still ahead, which must
/// go with the settings too. One that already doesn't, after travelling, holds up no other change.
pub(crate) struct Said {
    today: Option<Time>,
    coming: Vec<Time>,
}

impl Said {
    fn of(all: &[PlannedDay], settings: &Settings, now: &Zoned) -> Self {
        let today = day_of(now);
        let said = all
            .iter()
            .filter(|it| it.time != settings.week.time(Weekday::of(it.day)));
        let times = said.filter_map(|it| Some((it.day, it.time?)));
        let counts = |(day, at): &(Date, Time)| {
            days::is_ahead(*day, *at, now) && settings.clash_on(*at, *day == today).is_none()
        };
        let (todays, coming): (Vec<_>, Vec<_>) =
            times.filter(counts).partition(|(day, _)| *day == today);
        Self {
            today: todays.first().map(|(_, at)| *at),
            coming: coming.into_iter().map(|(_, at)| at).collect(),
        }
    }
}

impl Settings {
    /// In minutes before the Movement Time.
    pub fn first_nudges() -> [u8; 4] {
        FIRST_NUDGES
    }

    pub fn water_targets() -> RangeInclusive<u8> {
        WATER_TARGETS
    }

    /// In ml.
    pub fn bottle_sizes() -> RangeInclusive<u16> {
        BOTTLE_SIZES
    }

    /// On how many days a week the owner wants to move: as many weekdays as they chose.
    pub fn movement_target(&self) -> u8 {
        self.week.times().len() as u8
    }

    /// When the first Nudge comes for that Movement Time, and so when it is time.
    pub(crate) fn nudged_from(&self, at: Time) -> Time {
        let before = SignedDuration::from_mins(i64::from(self.first_nudge));
        at.wrapping_sub(before)
    }

    /// Switches a weekday on or off. On again, it has the time that it had, or that of the others.
    pub fn switch_weekday(&self, weekday: Weekday, is_on: bool) -> Setting {
        let at = is_on.then(|| self.week.time_if_on(weekday));
        Setting::Weekday { weekday, at }
    }

    /// Moves the week that Mavie suggests to the nearest time that goes with what the owner had
    /// set.
    pub(crate) fn fit_week(&mut self) {
        let weekday = Weekday::Monday;
        let at = self.week.time_if_on(weekday);
        let mut times = std::iter::once(at).chain(times_near(at));
        let fits = |at: &Time| self.clash_of_time(*at).is_none();
        self.week = Week::suggested(times.find(fits).unwrap_or(at));
    }

    /// What the bottles of a day make if the target is met.
    pub fn water_target_ml(&self) -> u32 {
        u32::from(self.water_target) * u32::from(self.bottle_ml)
    }

    /// Whether `setting` would change nothing.
    pub(crate) fn has(&self, setting: Setting) -> bool {
        self.with(setting) == *self
    }

    /// Why it can't be changed that way, if it can't. Then it stays as it is.
    fn conflict(&self, wanted: Setting, said: &Said) -> Option<Conflict> {
        let clash = self.with(wanted).clash(said)?;
        let works = |it: &Setting| self.with(*it).clash(said).is_none();
        let instead = nearest(wanted).find(works);
        Some(Conflict {
            clash: match (wanted, clash) {
                (_, Clash::OutOfRange | Clash::LeavesOutNight) => clash,
                (Setting::SilentFrom(_) | Setting::SilentUntil(_), _) => Clash::Silences,
                _ => clash,
            },
            instead: instead.filter(|it| !self.has(*it)),
        })
    }

    fn with(&self, setting: Setting) -> Self {
        let mut new = self.clone();
        match setting {
            Setting::FirstNudge(before) => new.first_nudge = before,
            Setting::Weekday { weekday, at } => new.week.set(weekday, at.map(whole_minute)),
            Setting::WaterTarget(bottles) => new.water_target = bottles,
            Setting::BottleMl(ml) => new.bottle_ml = ml,
            Setting::WaterTime { which, at } => *new.water_times.of_mut(which) = whole_minute(at),
            Setting::MealsAt(at) => new.meals_at = whole_minute(at),
            Setting::SilentFrom(at) => new.silence.from = whole_minute(at),
            Setting::SilentUntil(at) => new.silence.until = whole_minute(at),
            Setting::NoteInEveryNudge(in_every) => new.note_in_every_nudge = in_every,
            Setting::MeasuresUse(measures) => new.measures_use = measures,
        }
        new
    }

    /// The first thing that doesn't go together. Times are compared by how far into the owner's
    /// day they are, because it goes on after midnight.
    fn clash(&self, said: &Said) -> Option<Clash> {
        let is_in_range = FIRST_NUDGES.contains(&self.first_nudge)
            && WATER_TARGETS.contains(&self.water_target)
            && BOTTLE_SIZES.contains(&self.bottle_ml);
        let (until, from) = self.silence.around_day();
        let times = self.week.times();
        if !is_in_range {
            return Some(Clash::OutOfRange);
        } else if times.is_empty() {
            return Some(Clash::LastDay);
        } else if until < minutes_into_day(SILENT_AT_LEAST_UNTIL) || from <= until {
            return Some(Clash::LeavesOutNight);
        }
        let water = WaterTime::ALL.map(|which| self.water_times.of(which));
        let mut others = water.into_iter().chain([self.meals_at]).chain(said.today);
        let water = water.map(minutes_into_day);
        let least_apart = (water[1] - water[0]).min(water[2] - water[1]);
        let mut movement = times.into_iter().chain(said.coming.iter().copied());
        others
            .find_map(|at| self.silenced(at))
            .or_else(|| movement.find_map(|at| self.clash_of_time(at)))
            .or_else(|| match () {
                () if least_apart < 1 => Some(Clash::WaterOutOfOrder),
                () if minutes_into_day(self.meals_at) - water[2] < AN_HOUR => {
                    Some(Clash::MealsTooSoon)
                }
                () => None,
            })
    }

    /// Why no day can have that Movement Time, if none can. On today itself it may cost a Nudge or
    /// the Meal Question, so that the owner can pick any time that is left.
    pub(crate) fn clash_on(&self, at: Time, is_today: bool) -> Option<Clash> {
        if is_today {
            self.silenced(at)
        } else {
            self.clash_of_time(at)
        }
    }

    fn silenced(&self, at: Time) -> Option<Clash> {
        let (until, from) = self.silence.around_day();
        match minutes_into_day(at) {
            at if at < until => Some(Clash::StillSilent),
            at if at >= from => Some(Clash::SilentAgain),
            _ => None,
        }
    }

    fn clash_of_time(&self, at: Time) -> Option<Clash> {
        let (until, from) = self.silence.around_day();
        let calls = nudges::around(self);
        let [first, .., last] = calls;
        let minutes = minutes_into_day(at);
        let meals = giving_way::free_from(
            minutes_into_day(self.meals_at),
            calls.map(|by| minutes + by),
        );
        self.silenced(at).or(match () {
            () if minutes + first < until => Some(Clash::CallsTooEarly),
            () if minutes + last >= from => Some(Clash::CallsTooLate),
            () if minutes + first < until + COMEBACK_STANDS => Some(Clash::CallsTooSoon),
            () if meals >= from => Some(Clash::HoldsUpMeals),
            () => None,
        })
    }
}

/// Seconds come from nowhere but a request that the app didn't make.
pub(crate) fn whole_minute(at: Time) -> Time {
    time(at.hour(), at.minute(), 0, 0)
}

/// All other times of day, the nearest first. Round ones come before all others.
pub(crate) fn times_near(at: Time) -> impl Iterator<Item = Time> {
    let ways = move |by: i64| [by, -by].map(|by| at.wrapping_add(SignedDuration::from_mins(by)));
    let all = move || (1..=MINUTES_OF_DAY / 2).flat_map(ways);
    let round = all().filter(|at| at.minute() % 5 == 0);
    round.chain(all())
}

/// The same setting with other values, those near the wanted one first. Round times come before
/// all others.
fn nearest(wanted: Setting) -> Box<dyn Iterator<Item = Setting>> {
    fn numbers<T: Copy + Into<i64> + 'static>(
        all: impl IntoIterator<Item = T>,
        wanted: T,
        setting: fn(T) -> Setting,
    ) -> Box<dyn Iterator<Item = Setting>> {
        let mut all: Vec<T> = all.into_iter().collect();
        all.sort_by_key(|it| ((*it).into() - wanted.into()).abs());
        Box::new(all.into_iter().map(setting))
    }
    fn times(
        at: Time,
        setting: impl Fn(Time) -> Setting + 'static,
    ) -> Box<dyn Iterator<Item = Setting>> {
        Box::new(times_near(at).map(setting))
    }
    match wanted {
        Setting::Weekday {
            weekday,
            at: Some(at),
        } => times(at, move |at| Setting::Weekday {
            weekday,
            at: Some(at),
        }),
        Setting::WaterTime { which, at } => times(at, move |at| Setting::WaterTime { which, at }),
        Setting::MealsAt(at) => times(at, Setting::MealsAt),
        Setting::SilentFrom(at) => times(at, Setting::SilentFrom),
        Setting::SilentUntil(at) => times(at, Setting::SilentUntil),
        Setting::FirstNudge(it) => numbers(FIRST_NUDGES, it, Setting::FirstNudge),
        Setting::WaterTarget(it) => numbers(WATER_TARGETS, it, Setting::WaterTarget),
        Setting::BottleMl(it) => numbers(BOTTLE_SIZES, it, Setting::BottleMl),
        Setting::Weekday { at: None, .. }
        | Setting::NoteInEveryNudge(_)
        | Setting::MeasuresUse(_) => Box::new(std::iter::empty()),
    }
}

/// Changes one setting from now on, unless it conflicts with another. What already is stays:
/// past days, what went out, and what the owner said about today.
pub(crate) fn change(state: &mut State, setting: Setting, now: &Zoned) {
    let said = Said::of(&days::changeable(state, day_of(now)), &state.settings, now);
    if state.settings.has(setting) || state.settings.conflict(setting, &said).is_some() {
        return;
    }
    let new = state.settings.with(setting);
    let nudge = nudges::due_now(state, now);
    let water = water_nudges::due_now(state, now);
    let asks_about_meals = meal_push::is_due(state, now);
    match setting {
        Setting::Weekday { .. } => days::change_week(state, new.week, now),
        Setting::FirstNudge(_) => {
            state.settings = new;
            later::follow_first_nudge(state, now);
        }
        Setting::SilentFrom(_) | Setting::SilentUntil(_) => {
            state.settings = new;
            meal_push::follow_silence(state, now);
        }
        Setting::MealsAt(_) => {
            state.settings = new;
            meal_push::follow_time(state, now);
        }
        _ => state.settings = new,
    }
    // A late alarm must not bring what only the change makes due.
    if nudges::due_now(state, now) != nudge {
        state.nudges.forget_planned();
    }
    if water_nudges::due_now(state, now) != water {
        state.water_nudges.forget_planned();
    }
    if meal_push::is_due(state, now) && !asks_about_meals {
        state.meal_push.forget_planned();
    }
}

impl Screen {
    /// Why `wanted` can't be set now, if it can't. Then everything stays as it is.
    pub fn conflict(&self, wanted: Setting, now: &Zoned) -> Option<Conflict> {
        let said = Said::of(&self.days, &self.settings, now);
        self.settings.conflict(wanted, &said)
    }
}
