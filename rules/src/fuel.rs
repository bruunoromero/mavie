//! The owner's own notes about why they are doing this.

use crate::day_of;
use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// Far more than a note needs. It is counted in bytes because every note is stored as one
/// value together with everything else, and Cloudflare refuses values over 2 MB.
const MAX_BYTES: usize = 4_000;
/// Together with [`MAX_BYTES`], keeps that value small enough. About 10 are needed.
const MAX_NOTES: usize = 100;
/// The same, counting deleted notes that can still be brought back.
const MAX_STORED: usize = 120;
/// How many days after the day it was deleted a note can still be brought back. One would
/// be less than 24 hours for a phone that travels east, or when the clocks change.
const RESTORABLE_DAYS: i64 = 2;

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

/// A note as it is being written, and what the app sends to save it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelDraft {
    pub id: FuelId,
    pub text: String,
    /// The text it started from, empty for a new note. Without it, which is how the first
    /// version of the app sent notes, it replaces whatever is there.
    #[serde(default)]
    original: Option<String>,
}

impl FuelDraft {
    pub fn new(id: FuelId) -> Self {
        Self {
            id,
            text: String::new(),
            original: Some(String::new()),
        }
    }

    /// Begins to change a saved note.
    pub fn edit(fuel: &Fuel) -> Self {
        Self {
            id: fuel.id,
            text: fuel.text.clone(),
            original: Some(fuel.text.clone()),
        }
    }

    pub fn is_new(&self) -> bool {
        self.original.as_deref() == Some("")
    }

    /// Whether anything would be lost without it. Blank edges don't count.
    pub fn is_changed(&self) -> bool {
        self.original.as_deref() != Some(self.text.trim())
    }
}

/// Why a note can't be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuelRefusal {
    Blank,
    TooLong,
    /// There is no room for another note until one is deleted.
    Full,
    /// The note no longer has the text that the draft started from. The owner can still
    /// save theirs, with [`Screen::overrule_fuel`](crate::Screen::overrule_fuel).
    Changed,
    /// The note is gone. The owner can still save theirs, in the same way.
    Deleted,
}

/// Decides whether a draft can be saved next to the notes that are there.
pub(crate) fn refusal(draft: &FuelDraft, there: &[FuelEntry]) -> Option<FuelRefusal> {
    let text = draft.text.trim();
    if text.is_empty() {
        return Some(FuelRefusal::Blank);
    }
    if text.len() > MAX_BYTES {
        return Some(FuelRefusal::TooLong);
    }
    let mut notes = there.iter().filter_map(FuelEntry::note);
    if let Some(note) = notes.clone().find(|note| note.id == draft.id) {
        let is_current = |original: &String| *original == note.text;
        let is_fine = note.text == text || draft.original.as_ref().is_none_or(is_current);
        return (!is_fine).then_some(FuelRefusal::Changed);
    }
    let was_deleted = !draft.is_new() || there.contains(&FuelEntry::Deleted(draft.id));
    if was_deleted && draft.original.is_some() {
        return Some(FuelRefusal::Deleted);
    }
    notes.nth(MAX_NOTES - 1).map(|_| FuelRefusal::Full)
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
        #[serde(default)]
        strong: bool,
    },
    /// A note was deleted here and can still be brought back.
    Deleted(FuelId),
}

impl FuelEntry {
    pub(crate) fn note(&self) -> Option<&Fuel> {
        match self {
            Self::Note { fuel, .. } => Some(fuel),
            Self::Deleted(_) => None,
        }
    }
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
    /// Set while a deleted note can still be brought back. After that nothing of it is
    /// kept.
    #[serde(default)]
    deleted_on: Option<Date>,
}

impl Notes {
    pub(crate) fn write(&mut self, draft: FuelDraft, now: &Zoned) {
        if refusal(&draft, &self.entries(now)).is_some() {
            return;
        }
        let text = draft.text.trim().to_owned();
        match self.find(draft.id) {
            Some(stored) => {
                stored.text = text;
                stored.deleted_on = None;
            }
            None => self.0.push(StoredFuel {
                id: draft.id,
                text,
                strong: false,
                deleted_on: None,
            }),
        }
        self.make_room();
    }

    pub(crate) fn mark(&mut self, id: FuelId, strong: bool) {
        if let Some(stored) = self.find(id) {
            stored.strong = strong;
        }
    }

    pub(crate) fn delete(&mut self, id: FuelId, now: &Zoned) {
        if let Some(stored) = self.find(id) {
            stored.deleted_on = Some(day_of(now));
        }
    }

    pub(crate) fn restore(&mut self, id: FuelId) {
        if let Some(stored) = self.find(id) {
            stored.deleted_on = None;
        }
    }

    /// Drops what can't be brought back any more.
    pub(crate) fn forget_deleted(&mut self, now: &Zoned) {
        self.0.retain(|stored| stored.is_there(now));
    }

    /// Drops one of the notes deleted first if there are too many.
    fn make_room(&mut self) {
        if self.0.len() <= MAX_STORED {
            return;
        }
        let deleted = self.0.iter().filter(|stored| stored.deleted_on.is_some());
        if let Some(id) = deleted
            .min_by_key(|stored| stored.deleted_on)
            .map(|stored| stored.id)
        {
            self.0.retain(|stored| stored.id != id);
        }
    }

    pub(crate) fn has(&self, id: FuelId) -> bool {
        self.live().any(|(live, _)| live == id)
    }

    /// Whether it is a note, or can still be brought back.
    pub(crate) fn remembers(&self, id: FuelId) -> bool {
        self.0.iter().any(|stored| stored.id == id)
    }

    /// The words of a note that is not deleted.
    pub(crate) fn text(&self, id: FuelId) -> Option<&str> {
        let mut live = self.0.iter().filter(|stored| stored.deleted_on.is_none());
        let stored = live.find(|stored| stored.id == id)?;
        Some(&stored.text)
    }

    /// The notes that are not deleted, and whether each is strong.
    pub(crate) fn live(&self) -> impl Iterator<Item = (FuelId, bool)> + Clone {
        let live = self.0.iter().filter(|stored| stored.deleted_on.is_none());
        live.map(|stored| (stored.id, stored.strong))
    }

    fn find(&mut self, id: FuelId) -> Option<&mut StoredFuel> {
        self.0.iter_mut().find(|stored| stored.id == id)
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
        self.deleted_on
            .is_none_or(|day| day_of(now) <= day.saturating_add(RESTORABLE_DAYS.days()))
    }
}
