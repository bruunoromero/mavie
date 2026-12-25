//! Whether the owner ate in a way that did them good, which they say once a day in the evening.

use crate::{Screen, by_day::ByDay, timestamp};
use jiff::{
    Timestamp, Zoned,
    civil::{Time, time},
};
use serde::{Deserialize, Serialize};

/// From then on the home asks, until the day ends.
const ASKED_FROM: Time = time(20, 0, 0, 0);
/// When the push asks. From then on, Mavie says good night after the answer.
pub(crate) const PUSH_ASKS_AT: Time = time(22, 0, 0, 0);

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

impl Screen {
    /// What to say about meals now, in every situation. `None` as long as it isn't evening: then
    /// the page of the question leads to the home.
    pub fn meals(&self, now: &Zoned) -> Option<MealView> {
        let asked_from = self.day.to_datetime(ASKED_FROM);
        if !self.is_for(now) || now.datetime() < asked_from {
            return None;
        }
        let is_late = now.datetime() >= self.day.to_datetime(PUSH_ASKS_AT);
        Some(match self.meal_answer {
            None => MealView::Question,
            Some(MealAnswer::Yes | MealAnswer::KindOf) if is_late => MealView::CountsAndGoodNight,
            Some(MealAnswer::Yes | MealAnswer::KindOf) => MealView::Counts,
            Some(MealAnswer::No) => MealView::Thanks,
        })
    }

    /// The way to the question from the foot of the home, whatever else the home shows.
    pub fn way_to_meals(&self, now: &Zoned) -> Option<WayToMeals> {
        Some(match self.meals(now)? {
            MealView::Question => WayToMeals::Answer,
            MealView::Counts | MealView::CountsAndGoodNight | MealView::Thanks => {
                WayToMeals::Change
            }
        })
    }

    /// The times at which [`Screen::meals`] changes by itself.
    pub(crate) fn moments_of_meals(&self, now: &Zoned) -> impl Iterator<Item = Timestamp> {
        let late = self.meal_answer.map(|_| PUSH_ASKS_AT);
        [Some(ASKED_FROM), late]
            .into_iter()
            .flatten()
            .filter_map(|at| timestamp(self.day, at, now))
    }
}
