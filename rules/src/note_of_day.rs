//! Which of the owner's notes the home shows on which day.

use crate::{
    day_of,
    fuel::{FuelId, Notes},
};
use jiff::{
    ToSpan, Zoned,
    civil::{Date, date},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The first day that has a note, for notes from before any day was remembered. Which day
/// it is doesn't matter, but it must stay the same.
const FIRST_DAY: Date = date(2026, 12, 1);
/// How many times as likely a strong note is as another one.
const STRONG_WEIGHT: usize = 3;

/// What the last days showed until the last event.
///
/// Everything since then is worked out from it and from the notes, each day from the one
/// before. That always gives the same, because only an event can change the notes.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct NotesOfDays(BTreeMap<Date, Option<FuelId>>);

impl NotesOfDays {
    /// The note of a day, as long as `notes` are the same as after the last event.
    pub(crate) fn on(&self, day: Date, notes: &Notes) -> Option<FuelId> {
        let remembered = self.0.range(..=day).next_back();
        let (mut at, mut note) = remembered.map_or((FIRST_DAY, None), |(day, note)| (*day, *note));
        if !note.is_some_and(|id| notes.has(id)) {
            let before = self.0.get(&day_before(at)).copied().flatten();
            note = pick(at, notes, before);
        }
        while at < day {
            at = at.saturating_add(1.day());
            note = pick(at, notes, note);
        }
        note
    }

    /// Must come before any change of the notes, or today's would change too. Yesterday's is
    /// needed to replace today's with a different one if it is deleted, and for an owner
    /// who travels back to yesterday.
    pub(crate) fn remember(&mut self, now: &Zoned, notes: &Notes) {
        let today = day_of(now);
        let yesterday = day_before(today);
        if !self.0.contains_key(&yesterday) {
            self.0.insert(yesterday, self.on(yesterday, notes));
        }
        self.0.insert(today, self.on(today, notes));
        self.0.retain(|day, _| *day >= yesterday);
    }
}

fn day_before(day: Date) -> Date {
    day.saturating_sub(1.day())
}

/// Draws the note of a day, with a strong one more likely. It is only the same as the day
/// `before` when there is no other.
fn pick(day: Date, notes: &Notes, before: Option<FuelId>) -> Option<FuelId> {
    let is_only = notes.live().all(|(id, _)| Some(id) == before);
    let mut lots = notes
        .live()
        .filter(|(id, _)| is_only || Some(*id) != before)
        .flat_map(|(id, strong)| std::iter::repeat_n(id, if strong { STRONG_WEIGHT } else { 1 }));
    let count = lots.clone().count() as u64;
    let drawn = scramble(day).checked_rem(count)?;
    lots.nth(drawn as usize)
}

/// A number that looks random, but is always the same for a day (SplitMix64).
fn scramble(day: Date) -> u64 {
    let number = i64::from(day.year()) * 1000 + i64::from(day.day_of_year());
    let mixed = (number as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}
