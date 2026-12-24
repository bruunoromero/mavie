//! The owner's own notes about why they are doing this.

use crate::day_of;
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// Far more than a note needs. It is counted in bytes because every note is stored as one
/// value together with everything else, and Cloudflare refuses values over 2 MB.
const MAX_BYTES: usize = 4_000;
/// Together with [`MAX_BYTES`], keeps that value small enough. About 10 are needed.
const MAX_NOTES: usize = 100;

/// Tells one note from the others. The app picks it at random when a note is begun, so that
/// a repeated request to add a note is still about the same one. It must fit in 53 bits,
/// the most a JavaScript number holds exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelId(pub u64);

/// One note, as the owner writes and sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fuel {
    pub id: FuelId,
    pub text: String,
}

/// Why a note can't be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelRefusal {
    Blank,
    TooLong,
    /// There is no room for another note until one is deleted.
    Full,
}

/// Decides whether a note can be saved next to the ones that are there.
pub(crate) fn refusal(fuel: &Fuel, there: impl Iterator<Item = FuelId>) -> Option<FuelRefusal> {
    let text = fuel.text.trim();
    if text.is_empty() {
        return Some(FuelRefusal::Blank);
    }
    if text.len() > MAX_BYTES {
        return Some(FuelRefusal::TooLong);
    }
    let ids: Vec<_> = there.collect();
    (ids.len() >= MAX_NOTES && !ids.contains(&fuel.id)).then_some(FuelRefusal::Full)
}

/// One place in the list of notes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FuelEntry {
    Note {
        /// Flat, so that an app from before notes could be strong still reads the list.
        #[serde(flatten)]
        fuel: Fuel,
        /// Whether the owner marked it as one that hits hardest.
        strong: bool,
    },
    /// A note was deleted here and can still be brought back.
    Deleted(FuelId),
}

/// Every note, oldest first.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Notes(Vec<StoredFuel>);

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredFuel {
    id: FuelId,
    text: String,
    #[serde(default)]
    strong: bool,
    /// Set while a deleted note can still be brought back, which is until this day ends
    /// or another note is deleted. After that nothing of it is kept.
    #[serde(default)]
    deleted_on: Option<Date>,
}

impl Notes {
    pub(crate) fn write(&mut self, fuel: Fuel) {
        let there = self.0.iter().filter(|stored| stored.deleted_on.is_none());
        if refusal(&fuel, there.map(|stored| stored.id)).is_some() {
            return;
        }
        let text = fuel.text.trim().to_owned();
        match self.0.iter_mut().find(|stored| stored.id == fuel.id) {
            // If it was deleted meanwhile, the owner's new words count for more.
            Some(stored) => {
                stored.text = text;
                stored.deleted_on = None;
            }
            None => self.0.push(StoredFuel {
                id: fuel.id,
                text,
                strong: false,
                deleted_on: None,
            }),
        }
    }

    pub(crate) fn mark(&mut self, id: FuelId, strong: bool) {
        for stored in self.0.iter_mut().filter(|stored| stored.id == id) {
            stored.strong = strong;
        }
    }

    pub(crate) fn delete(&mut self, id: FuelId, now: &Zoned) {
        if !self.0.iter().any(|stored| stored.id == id) {
            return;
        }
        // Only the last one can be brought back.
        self.0
            .retain(|stored| stored.id == id || stored.deleted_on.is_none());
        for stored in self.0.iter_mut().filter(|stored| stored.id == id) {
            stored.deleted_on = Some(day_of(now));
        }
    }

    pub(crate) fn restore(&mut self, id: FuelId) {
        for stored in self.0.iter_mut().filter(|stored| stored.id == id) {
            stored.deleted_on = None;
        }
    }

    /// Drops what was deleted on another day.
    pub(crate) fn forget_deleted(&mut self, now: &Zoned) {
        self.0.retain(|stored| stored.is_there(now));
    }

    /// What the owner sees, newest first.
    pub(crate) fn entries(&self, now: &Zoned) -> Vec<FuelEntry> {
        self.0
            .iter()
            .rev()
            .filter(|stored| stored.is_there(now))
            .map(|stored| match stored.deleted_on {
                Some(_) => FuelEntry::Deleted(stored.id),
                None => FuelEntry::Note {
                    fuel: Fuel {
                        id: stored.id,
                        text: stored.text.clone(),
                    },
                    strong: stored.strong,
                },
            })
            .collect()
    }
}

impl StoredFuel {
    /// Whether it is a note, or can be one again.
    fn is_there(&self, now: &Zoned) -> bool {
        self.deleted_on.is_none_or(|day| day == day_of(now))
    }
}
