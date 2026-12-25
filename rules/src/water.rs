//! Water, in bottles.

use crate::{Action, Screen, day_of};
use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::BTreeMap};

/// More in one day would be a slip.
const MOST_BOTTLES: u8 = 20;

/// How many are good for a day.
pub(crate) const TARGET: u8 = 2;

pub(crate) fn bounded(bottles: u8) -> u8 {
    bottles.min(MOST_BOTTLES)
}

/// How many the owner logged on the last days. Only today's are ever shown.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Bottles(BTreeMap<Date, u8>);

impl Bottles {
    pub(crate) fn on(&self, day: Date) -> u8 {
        self.0.get(&day).copied().unwrap_or_default()
    }

    /// Changes nothing on another day than the one it is said for. Yesterday's stay for an owner
    /// who travels back to it.
    pub(crate) fn set(&mut self, day: Date, bottles: u8, now: &Zoned) {
        let today = day_of(now);
        if day == today {
            self.0.insert(day, bounded(bottles));
            self.0
                .retain(|day, _| *day >= today.saturating_sub(1.day()));
        }
    }
}

/// What Mavie says to a bottle that was just logged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottleResponse {
    First,
    /// It reached the target.
    Target,
    /// Beyond it.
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
    /// measure, so the count stands alone.
    pub fn bottles_target(&self) -> Option<u8> {
        (self.bottles <= TARGET).then_some(TARGET)
    }

    /// What Mavie says now that this newer screen shows that `action` was saved, if it logged
    /// one of today's bottles.
    pub fn bottle_response(&self, action: &Action) -> Option<BottleResponse> {
        let Action::AddBottle { day, makes } = action else {
            return None;
        };
        let is_saved = *day == self.day && self.bottles == bounded(*makes);
        is_saved.then_some(match self.bottles.cmp(&TARGET) {
            Ordering::Less => BottleResponse::First,
            Ordering::Equal => BottleResponse::Target,
            Ordering::Greater => BottleResponse::More,
        })
    }
}
