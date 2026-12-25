//! Whether the owner ate in a way that did them good, which they say once a day in the evening.

use crate::{Screen, day_of, timestamp};
use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{Date, Time, time},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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

/// The answers that the present needs: that of the newest day, and of the days next to it, which
/// travelling can bring back.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Meals(BTreeMap<Date, MealAnswer>);

impl Meals {
    /// Changes nothing if `day` isn't today, so that a late request can't answer for another.
    pub(crate) fn set(&mut self, day: Date, answer: MealAnswer, now: &Zoned) {
        if day != day_of(now) {
            return;
        }
        self.0.insert(day, answer);
        self.0.retain(|it, _| *it >= day.saturating_sub(1.day()));
    }

    pub(crate) fn on(&self, day: Date) -> Option<MealAnswer> {
        self.0.get(&day).copied()
    }
}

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

    /// The times at which [`Screen::meals`] changes by itself.
    pub(crate) fn moments_of_meals(&self, now: &Zoned) -> impl Iterator<Item = Timestamp> {
        let late = self.meal_answer.map(|_| PUSH_ASKS_AT);
        [Some(ASKED_FROM), late]
            .into_iter()
            .flatten()
            .filter_map(|at| timestamp(self.day, at, now))
    }
}
