//! Takes the owner's notes in turn.

use crate::fuel::{FuelId, Notes};
use serde::{Deserialize, Serialize};

/// The notes that had their turn, each once, the latest last.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Turns(Vec<FuelId>);

impl Turns {
    /// The one of `notes` whose turn it is: the first that had none yet, or else the one whose
    /// turn was longest ago.
    pub(crate) fn next(&self, notes: impl Iterator<Item = FuelId>) -> Option<FuelId> {
        let turn = |id: &FuelId| self.0.iter().position(|had| had == id);
        notes.min_by_key(turn)
    }

    pub(crate) fn take(&mut self, note: FuelId, notes: &Notes) {
        self.0.retain(|id| *id != note && notes.remembers(*id));
        self.0.push(note);
    }
}
