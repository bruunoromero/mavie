//! Water, in bottles.

use crate::{Action, Screen, by_day::ByDay};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// More in one day would be a slip.
const MOST_BOTTLES: u8 = 20;

pub(crate) fn bounded(bottles: u8) -> u8 {
    bottles.min(MOST_BOTTLES)
}

/// How many the owner had. Only today's are ever shown.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Bottles(ByDay<u8>);

impl Bottles {
    pub(crate) fn on(&self, day: Date) -> u8 {
        self.0.on(day).unwrap_or_default()
    }

    pub(crate) fn set(&mut self, day: Date, bottles: u8, now: &Zoned) {
        self.0.set(day, bounded(bottles), now);
    }
}

/// What Mavie says to a bottle that was just added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottleResponse {
    First,
    /// It reached the target.
    Target,
    /// Beyond it, or simply another one in a Vacation.
    More,
}

impl BottleResponse {
    pub const ALL: [Self; 3] = [Self::First, Self::Target, Self::More];
}

impl Screen {
    /// What a tap on the bottle does.
    pub fn add_bottle(&self) -> Action {
        Action::AddBottle {
            day: self.day,
            makes: bounded(self.bottles.saturating_add(1)),
        }
    }

    /// What takes the last one back, if there is one.
    pub fn undo_bottle(&self) -> Option<Action> {
        let leaves = self.bottles.checked_sub(1)?;
        Some(Action::UndoBottle {
            day: self.day,
            leaves,
        })
    }

    /// How many bottles to show today's against. Beyond the target there is nothing left to
    /// measure, and in a Vacation nothing may seem to be missing, so the count stands alone.
    pub fn bottles_target(&self) -> Option<u8> {
        let target = self.settings.water_target;
        (self.bottles <= target && !self.is_on_vacation()).then_some(target)
    }

    /// What Mavie says now that this newer screen shows that `action` was saved, if it added
    /// one of today's bottles.
    pub fn bottle_response(&self, action: &Action) -> Option<BottleResponse> {
        let Action::AddBottle { day, makes } = action else {
            return None;
        };
        let is_saved = *day == self.day && self.bottles == bounded(*makes);
        is_saved.then_some(match self.bottles.cmp(&self.settings.water_target) {
            // There is no target to speak of.
            _ if self.is_on_vacation() && self.bottles > 1 => BottleResponse::More,
            _ if self.is_on_vacation() => BottleResponse::First,
            Ordering::Less => BottleResponse::First,
            Ordering::Equal => BottleResponse::Target,
            Ordering::Greater => BottleResponse::More,
        })
    }
}
