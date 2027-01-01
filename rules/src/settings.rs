//! What the owner can set, which of it goes together, and what follows from a change.

use crate::{
    DayKind, HomeWeekdays, MovementSlot, Screen, State, WaterTime, Weekday,
    clock::{MINUTES_OF_DAY, Silence, minutes_into_day},
    days, giving_way, later, meal_push, moved_slot, nudges, water_nudges,
};
use jiff::{
    SignedDuration, Zoned,
    civil::{Time, time},
};
use serde::{Deserialize, Serialize};
use std::{mem::discriminant, ops::RangeInclusive};

/// How many minutes before a slot its first Nudge can come.
const FIRST_NUDGES: [u8; 4] = [10, 15, 20, 30];
/// What it is until the owner sets one.
const MOVEMENT_TARGET: u8 = 3;
const MOVEMENT_TARGETS: RangeInclusive<u8> = 1..=7;
const WATER_TARGETS: RangeInclusive<u8> = 1..=6;
const BOTTLE_SIZES: RangeInclusive<u16> = 100..=3000;
/// The least time from one slot to the next, and from the last Nudge for Water to the Meal
/// Question, in minutes.
const AN_HOUR: i64 = 60;
/// Mavie sleeps until the sky of the morning, so silence lasts that long at least.
const SILENT_AT_LEAST_UNTIL: Time = time(5, 0, 0, 0);
/// The least time from the question of the day, which comes when silence ends, to the first Nudge,
/// in minutes. Otherwise it would have nothing left to ask, or its alarm would come too late.
const QUESTION_STANDS: i64 = 15;

/// When the slots start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SlotTimes {
    before_work: Time,
    lunch: Time,
    after_work: Time,
}

impl Default for SlotTimes {
    fn default() -> Self {
        Self {
            before_work: time(11, 0, 0, 0),
            lunch: time(13, 0, 0, 0),
            after_work: time(19, 0, 0, 0),
        }
    }
}

impl SlotTimes {
    /// Once this has come, the slot is past.
    pub fn of(&self, slot: MovementSlot) -> Time {
        match slot {
            MovementSlot::BeforeWork => self.before_work,
            MovementSlot::Lunch => self.lunch,
            MovementSlot::AfterWork => self.after_work,
        }
    }

    fn of_mut(&mut self, slot: MovementSlot) -> &mut Time {
        match slot {
            MovementSlot::BeforeWork => &mut self.before_work,
            MovementSlot::Lunch => &mut self.lunch,
            MovementSlot::AfterWork => &mut self.after_work,
        }
    }
}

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
    pub slot_times: SlotTimes,
    /// How many minutes before its slot the first Nudge comes.
    pub first_nudge: u8,
    /// Those from today on. What they were before is kept apart ([`State::home_weekdays_before`]).
    pub home_weekdays: HomeWeekdays,
    /// `None` until the owner sets it, also to what it is without that.
    movement_target: Option<u8>,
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
            slot_times: SlotTimes::default(),
            first_nudge: 15,
            home_weekdays: HomeWeekdays::default(),
            movement_target: None,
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
            slot_times: SlotTimes {
                before_work: time(7, 30, 0, 0),
                lunch: time(12, 0, 0, 0),
                after_work: time(18, 0, 0, 0),
            },
            home_weekdays: HomeWeekdays::EVERY_DAY,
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
    SlotTime {
        slot: MovementSlot,
        at: Time,
    },
    /// How many minutes before its slot the first Nudge comes: one of
    /// [`Settings::first_nudges`].
    FirstNudge(u8),
    /// What that day of each week is from today on. A day that the owner flipped stays as they
    /// said.
    Weekday {
        weekday: Weekday,
        kind: DayKind,
    },
    /// Days a week.
    MovementTarget(u8),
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
    /// What accepts [`Proposal::TwoDays`](crate::Proposal::TwoDays).
    pub const TWO_DAYS: Self = Self::MovementTarget(2);
    /// What declines it, which nothing asks about again then.
    pub const THREE_DAYS: Self = Self::MovementTarget(MOVEMENT_TARGET);

    /// The time of day that it names, if it is one.
    pub fn time(self) -> Option<Time> {
        match self {
            Self::SlotTime { at, .. }
            | Self::WaterTime { at, .. }
            | Self::MealsAt(at)
            | Self::SilentFrom(at)
            | Self::SilentUntil(at) => Some(at),
            Self::FirstNudge(_)
            | Self::Weekday { .. }
            | Self::MovementTarget(_)
            | Self::WaterTarget(_)
            | Self::BottleMl(_)
            | Self::NoteInEveryNudge(_)
            | Self::MeasuresUse(_) => None,
        }
    }

    /// Whether both change the same thing, whatever to.
    pub fn is_about_same(self, other: Self) -> bool {
        match (self, other) {
            (Self::SlotTime { slot, .. }, Self::SlotTime { slot: other, .. }) => slot == other,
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
    /// Its first Nudge would leave no room for the question of the day.
    AsksFirst,
    /// Its last Nudge would come once Mavie is silent again.
    CallsTooLate,
    /// The slots would be less than an hour apart, or in another order.
    SlotsTooClose,
    /// The Nudges for Water would come in another order.
    WaterOutOfOrder,
    /// The Meal Question would come less than an hour after the last Nudge for Water.
    MealsTooSoon,
    /// The Meal Question would wait for the Nudges of a slot until Mavie is silent again.
    HoldsUpMeals,
    /// The silent hours would leave out some of the night.
    LeavesOutNight,
    /// The silent hours would cover something that Mavie has to say.
    Silences,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub clash: Clash,
    /// The nearest value that works, preferably a round one. `None` if that is the one it has.
    pub instead: Option<Setting>,
}

impl Settings {
    /// In minutes before a slot.
    pub fn first_nudges() -> [u8; 4] {
        FIRST_NUDGES
    }

    pub fn movement_targets() -> RangeInclusive<u8> {
        MOVEMENT_TARGETS
    }

    pub fn water_targets() -> RangeInclusive<u8> {
        WATER_TARGETS
    }

    /// In ml.
    pub fn bottle_sizes() -> RangeInclusive<u16> {
        BOTTLE_SIZES
    }

    /// On how many days a week the owner wants to move.
    pub fn movement_target(&self) -> u8 {
        self.movement_target.unwrap_or(MOVEMENT_TARGET)
    }

    /// Whether the owner ever set it, also to what it was.
    pub(crate) fn has_own_movement_target(&self) -> bool {
        self.movement_target.is_some()
    }

    /// When the first Nudge of the slot comes, and so when it is time.
    pub fn nudged_from(&self, slot: MovementSlot) -> Time {
        let before = SignedDuration::from_mins(i64::from(self.first_nudge));
        self.slot_times.of(slot).wrapping_sub(before)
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
    pub fn conflict(&self, wanted: Setting) -> Option<Conflict> {
        let clash = self.with(wanted).clash()?;
        let works = |it: &Setting| self.with(*it).clash().is_none();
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
        let minute = |at: Time| time(at.hour(), at.minute(), 0, 0);
        let mut new = self.clone();
        match setting {
            Setting::SlotTime { slot, at } => *new.slot_times.of_mut(slot) = minute(at),
            Setting::FirstNudge(before) => new.first_nudge = before,
            Setting::Weekday { weekday, kind } => new.home_weekdays.set(weekday, kind),
            Setting::MovementTarget(days) => new.movement_target = Some(days),
            Setting::WaterTarget(bottles) => new.water_target = bottles,
            Setting::BottleMl(ml) => new.bottle_ml = ml,
            Setting::WaterTime { which, at } => *new.water_times.of_mut(which) = minute(at),
            Setting::MealsAt(at) => new.meals_at = minute(at),
            Setting::SilentFrom(at) => new.silence.from = minute(at),
            Setting::SilentUntil(at) => new.silence.until = minute(at),
            Setting::NoteInEveryNudge(in_every) => new.note_in_every_nudge = in_every,
            Setting::MeasuresUse(measures) => new.measures_use = measures,
        }
        new
    }

    /// The first thing that doesn't go together. Times are compared by how far into the owner's
    /// day they are, because it goes on after midnight.
    fn clash(&self) -> Option<Clash> {
        let is_in_range = FIRST_NUDGES.contains(&self.first_nudge)
            && MOVEMENT_TARGETS.contains(&self.movement_target())
            && WATER_TARGETS.contains(&self.water_target)
            && BOTTLE_SIZES.contains(&self.bottle_ml);
        if !is_in_range {
            return Some(Clash::OutOfRange);
        }
        let (until, from) = self.silence.around_day();
        if until < minutes_into_day(SILENT_AT_LEAST_UNTIL) || from <= until {
            return Some(Clash::LeavesOutNight);
        }
        let silent = |first: i64, last: i64, early: Clash, late: Clash| match () {
            () if first < until => Some(early),
            () if last >= from => Some(late),
            () => None,
        };
        let slots = MovementSlot::ALL.map(|slot| minutes_into_day(self.slot_times.of(slot)));
        let water = WaterTime::ALL.map(|which| minutes_into_day(self.water_times.of(which)));
        let meals = minutes_into_day(self.meals_at);
        let mut times = slots.into_iter().chain(water).chain([meals]);
        let calls = nudges::from_slot(self);
        let [first, .., last] = calls;
        let itself = times.find_map(|at| silent(at, at, Clash::StillSilent, Clash::SilentAgain));
        let nudges = || {
            slots.into_iter().find_map(|at| {
                let (early, late) = (Clash::CallsTooEarly, Clash::CallsTooLate);
                silent(at + first, at + last, early, late)
            })
        };
        let has_asked = |at: &i64| at + first >= until + QUESTION_STANDS;
        // Any of them can be the one of a day.
        let is_held_up = |at: &i64| giving_way::free_from(meals, calls.map(|by| at + by)) >= from;
        itself.or_else(nudges).or_else(|| {
            let least_apart = |all: [i64; 3]| (all[1] - all[0]).min(all[2] - all[1]);
            match () {
                () if !slots.iter().all(has_asked) => Some(Clash::AsksFirst),
                () if least_apart(slots) < AN_HOUR => Some(Clash::SlotsTooClose),
                () if least_apart(water) < 1 => Some(Clash::WaterOutOfOrder),
                () if meals - water[2] < AN_HOUR => Some(Clash::MealsTooSoon),
                () if slots.iter().any(is_held_up) => Some(Clash::HoldsUpMeals),
                () => None,
            }
        })
    }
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
    let times = |at: Time, setting: Box<dyn Fn(Time) -> Setting>| {
        let ways =
            move |by: i64| [by, -by].map(|by| at.wrapping_add(SignedDuration::from_mins(by)));
        let all = move || (1..=MINUTES_OF_DAY / 2).flat_map(ways);
        let round = all().filter(|at| at.minute() % 5 == 0);
        Box::new(round.chain(all()).map(setting)) as Box<dyn Iterator<Item = Setting>>
    };
    match wanted {
        Setting::SlotTime { slot, at } => {
            times(at, Box::new(move |at| Setting::SlotTime { slot, at }))
        }
        Setting::WaterTime { which, at } => {
            times(at, Box::new(move |at| Setting::WaterTime { which, at }))
        }
        Setting::MealsAt(at) => times(at, Box::new(Setting::MealsAt)),
        Setting::SilentFrom(at) => times(at, Box::new(Setting::SilentFrom)),
        Setting::SilentUntil(at) => times(at, Box::new(Setting::SilentUntil)),
        Setting::FirstNudge(it) => numbers(FIRST_NUDGES, it, Setting::FirstNudge),
        Setting::MovementTarget(it) => numbers(MOVEMENT_TARGETS, it, Setting::MovementTarget),
        Setting::WaterTarget(it) => numbers(WATER_TARGETS, it, Setting::WaterTarget),
        Setting::BottleMl(it) => numbers(BOTTLE_SIZES, it, Setting::BottleMl),
        Setting::Weekday { .. } | Setting::NoteInEveryNudge(_) | Setting::MeasuresUse(_) => {
            Box::new(std::iter::empty())
        }
    }
}

/// Changes one setting from now on, unless it conflicts with another. What already is stays:
/// past days, what went out, and what the owner said about today.
pub(crate) fn change(state: &mut State, setting: Setting, now: &Zoned) {
    if state.settings.has(setting) || state.settings.conflict(setting).is_some() {
        return;
    }
    let new = state.settings.with(setting);
    let nudge = nudges::due_now(state, now);
    let water = water_nudges::due_now(state, now);
    let asks_about_meals = meal_push::is_due(state, now);
    match setting {
        Setting::Weekday { .. } => days::change_weekdays(state, new.home_weekdays, now),
        Setting::SlotTime { slot, .. } => {
            let was = std::mem::replace(&mut state.settings, new)
                .slot_times
                .of(slot);
            moved_slot::follow(state, slot, was, now);
        }
        Setting::FirstNudge(_) => {
            state.settings = new;
            later::follow_slot(state, now);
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
    /// When `slot` starts.
    pub fn starts(&self, slot: MovementSlot) -> Time {
        self.settings.slot_times.of(slot)
    }
}
