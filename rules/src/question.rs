//! "Moving today? When?", which Mavie asks on every Home Day, and what the owner answered.

use crate::{SlotTimes, State, day_of, on_day, unanswered_slot};
use jiff::{
    Zoned,
    civil::{Date, DateTime},
};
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
    pub const ALL: [Self; 3] = [Self::BeforeWork, Self::Lunch, Self::AfterWork];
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

/// A skip or another slot ends a Tiny Version and a Later, but not the slot that the day already
/// goes by.
pub(crate) fn answer(state: &mut State, answer: Answer, now: &Zoned) {
    let today = day_of(now);
    let standing = || unanswered_slot(state, today).map(Answer::Slot);
    if state.answers.on(today).or_else(standing) != Some(answer) || answer == Answer::Skip {
        state.tiny = None;
        state.later = None;
        state.set_aside.forget_laters();
    }
    state.answers.set(today, answer);
}

impl Answers {
    /// Also takes a slot that is already past: it was still ahead when the owner tapped it.
    fn set(&mut self, day: Date, answer: Answer) {
        self.0.insert(day, answer);
    }

    /// Leaves the day without an answer, unless that is a slot. Tells whether there was a skip.
    pub(crate) fn take_back_skip(&mut self, day: Date) -> bool {
        let is_skipped = self.on(day) == Some(Answer::Skip);
        if is_skipped {
            self.0.remove(&day);
        }
        is_skipped
    }

    pub(crate) fn on(&self, day: Date) -> Option<Answer> {
        self.0.get(&day).copied()
    }

    /// The slot that `today` goes by without an answer: the Usual Slot. If `today` only wants
    /// one since then, it is one that was still ahead, or `None` if none was.
    pub(crate) fn unanswered_slot(
        &self,
        today: Date,
        since: Option<DateTime>,
        slot_times: &SlotTimes,
    ) -> Option<MovementSlot> {
        let was_ahead = |slot: &MovementSlot| {
            since.is_none_or(|since| on_day(today, slot_times.of(*slot)) > since)
        };
        let usual = self.usual_slot(today);
        [usual].into_iter().chain(MovementSlot::ALL).find(was_ahead)
    }

    /// The slot picked on most days before `today`, and of several the one picked last. After
    /// work if there was no pick yet.
    fn usual_slot(&self, today: Date) -> MovementSlot {
        let last_picked = |slot| {
            let before = self.0.range(..today);
            let picks = before.filter(|(_, answer)| **answer == Answer::Slot(slot));
            let days: Vec<_> = picks.map(|(day, _)| *day).collect();
            Some((days.len(), *days.last()?, slot))
        };
        let picked = MovementSlot::ALL.into_iter().filter_map(last_picked);
        picked
            .max_by_key(|(days, last, _)| (*days, *last))
            .map(|(_, _, slot)| slot)
            .unwrap_or(MovementSlot::AfterWork)
    }
}
