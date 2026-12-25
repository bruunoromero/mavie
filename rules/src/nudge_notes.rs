//! Which of the owner's notes a Nudge carries, and how a push carries one.

use crate::{fuel::Notes, turns::Turns};
use serde::{Deserialize, Serialize};

/// How many characters of a note fit the few lines that a lock screen has for the body of a push,
/// together with [`MORE`]. It also keeps the push far below the 4096 bytes that push services
/// take, although a declarative one has the note twice.
const LONGEST: usize = 160;
/// Stands for the rest of a note.
const MORE: char = '…';

/// The turns of the notes in Nudges.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct NudgeNotes(Turns);

impl NudgeNotes {
    /// The words of the next one, if there is any.
    pub(crate) fn take_next(&mut self, notes: &Notes) -> Option<String> {
        let next = self.0.next(notes.live().map(|(id, _)| id))?;
        self.0.take(next, notes);
        notes.text(next).map(shorten)
    }
}

/// Puts a note on one line and ends a long one after a whole word.
pub(crate) fn shorten(text: &str) -> String {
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
