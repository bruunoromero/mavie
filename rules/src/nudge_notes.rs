//! Which of the owner's notes a Nudge carries.

use crate::fuel::{FuelId, Notes};
use serde::{Deserialize, Serialize};

/// How many characters of a note fit a lock screen, together with [`MORE`]. It also keeps the
/// push far below the 4096 bytes that push services take.
const LONGEST: usize = 80;
/// Stands for the rest of a note.
const MORE: char = '…';

/// The notes that Nudges carried, each once, the latest last.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct NudgeNotes(Vec<FuelId>);

impl NudgeNotes {
    /// The words of the next one, if there is any: the oldest that none carried yet, or else
    /// the one that was longest ago.
    pub(crate) fn take_next(&mut self, notes: &Notes) -> Option<String> {
        let turn = |id: FuelId| self.0.iter().position(|carried| *carried == id);
        let (next, _) = notes.live().min_by_key(|(id, _)| turn(*id))?;
        self.0.retain(|id| *id != next && notes.remembers(*id));
        self.0.push(next);
        notes.text(next).map(shorten)
    }
}

/// Puts a note on one line and ends a long one after a whole word.
fn shorten(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= LONGEST {
        return line;
    }
    // With the character after it, which tells whether the last word is whole.
    let start: String = line.chars().take(LONGEST).collect();
    let words = match start.rsplit_once(' ') {
        Some((words, _)) => words.to_owned(),
        None => start.chars().take(LONGEST - 1).collect(),
    };
    format!(
        "{}{MORE}",
        words.trim_end_matches([',', ';', ':', '.', '-', '–', '—', ' '])
    )
}
