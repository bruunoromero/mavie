//! Whether the owner ate in a way that did them good, which they say once a day.

use crate::{
    Screen, Settings, Sky, by_day::ByDay, clock::minutes_into_day, on_day, sky, timestamp,
};
use jiff::{
    SignedDuration, Timestamp, Zoned,
    civil::{Time, time},
};
use serde::{Deserialize, Serialize};

/// From then on the home asks, until the day ends.
const ASKED_FROM: Time = time(20, 0, 0, 0);
/// If the push asks early, the home does so this long before it.
const ASKED_BEFORE_PUSH: SignedDuration = SignedDuration::from_hours(2);
/// From then on, Mavie says good night after the answer.
const LATE_FROM: Time = time(22, 0, 0, 0);

/// How the owner ate, by what they feel about it and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MealAnswer {
    Yes,
    KindOf,
    No,
}

pub(crate) type Meals = ByDay<MealAnswer>;

/// What Mavie says about the owner's meals of today. It never says which answer it was, and
/// nothing at all while nobody asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MealView {
    /// There is no answer yet.
    Question,
    /// "Yes" and "kind of" both count.
    Counts,
    /// The same, too early to speak of the night.
    CountsByDay,
    /// The same, late enough to wish a good night.
    CountsAndGoodNight,
    /// Thanks for an honest "no".
    Thanks,
}

/// How the foot of the home leads to the question. It never says which answer there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayToMeals {
    /// To give an answer.
    Answer,
    /// To change the one that there is.
    Change,
}

impl WayToMeals {
    /// Whether it stands where the note of the day would be, instead of below it.
    pub fn replaces_note(self) -> bool {
        self == Self::Answer
    }
}

fn asked_from(settings: &Settings) -> Time {
    let before_push = settings.meals_at.wrapping_sub(ASKED_BEFORE_PUSH);
    if minutes_into_day(before_push) < minutes_into_day(ASKED_FROM) {
        before_push
    } else {
        ASKED_FROM
    }
}

impl Screen {
    /// What to say about meals now, in every situation. `None` as long as it is too early, and in a
    /// Vacation: then the page of the question leads to the home.
    pub fn meals(&self, now: &Zoned) -> Option<MealView> {
        let asked_from = on_day(self.day, asked_from(&self.settings));
        if self.is_on_vacation() || !self.is_for(now) || now.datetime() < asked_from {
            return None;
        }
        let is_late = now.datetime() >= on_day(self.day, LATE_FROM);
        Some(match self.meal_answer {
            None => MealView::Question,
            Some(MealAnswer::Yes | MealAnswer::KindOf) if is_late => MealView::CountsAndGoodNight,
            Some(MealAnswer::Yes | MealAnswer::KindOf) => match sky(now) {
                Sky::Morning | Sky::Afternoon => MealView::CountsByDay,
                Sky::Sunset | Sky::Night => MealView::Counts,
            },
            Some(MealAnswer::No) => MealView::Thanks,
        })
    }

    /// The way to the question from the foot of the home, whatever else the home shows.
    pub fn way_to_meals(&self, now: &Zoned) -> Option<WayToMeals> {
        Some(match self.meals(now)? {
            MealView::Question => WayToMeals::Answer,
            MealView::Counts
            | MealView::CountsByDay
            | MealView::CountsAndGoodNight
            | MealView::Thanks => WayToMeals::Change,
        })
    }

    /// The times at which [`Screen::meals`] changes by itself.
    pub(crate) fn moments_of_meals(&self, now: &Zoned) -> impl Iterator<Item = Timestamp> {
        let late = self.meal_answer.map(|_| LATE_FROM);
        [Some(asked_from(&self.settings)), late]
            .into_iter()
            .flatten()
            .filter_map(|at| timestamp(self.day, at, now))
    }
}
