//! "Moving today? When?", which Mavie asks on every Home Day, and what the owner answered.

use jiff::civil::{Date, Time, time};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The part of a Home Day that the owner picks for Movement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementSlot {
    BeforeWork,
    Lunch,
    AfterWork,
}

impl MovementSlot {
    /// In the order of the day.
    pub(crate) const ALL: [Self; 3] = [Self::BeforeWork, Self::Lunch, Self::AfterWork];

    /// Once this has come, the slot is past.
    pub fn starts(self) -> Time {
        match self {
            Self::BeforeWork => time(11, 0, 0, 0),
            Self::Lunch => time(13, 0, 0, 0),
            Self::AfterWork => time(19, 0, 0, 0),
        }
    }
}

/// What the owner said about moving on one day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Slot(MovementSlot),
    /// Not on that day: a Conscious Skip.
    Skip,
}

/// The last answer of each day that has one.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Answers(BTreeMap<Date, Answer>);

impl Answers {
    /// Also takes a slot that is already past: it was still ahead when the owner tapped it.
    pub(crate) fn set(&mut self, day: Date, answer: Answer) {
        self.0.insert(day, answer);
    }

    /// Leaves the day without an answer, unless that is a slot.
    pub(crate) fn take_back_skip(&mut self, day: Date) {
        if self.on(day) == Some(Answer::Skip) {
            self.0.remove(&day);
        }
    }

    pub(crate) fn on(&self, day: Date) -> Option<Answer> {
        self.0.get(&day).copied()
    }
}
