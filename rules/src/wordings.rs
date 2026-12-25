//! Which wording of its message a push has.

use crate::{Message, Push};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The first wording of every message.
pub(crate) const FIRST: u8 = 1;

impl Message {
    /// How many wordings it has, also below one of the owner's notes. `push` in
    /// `frontend/locales/` has the words of each.
    pub fn wordings(self, below_note: bool) -> u8 {
        if below_note && !self.has_own_below_note() {
            return 4;
        }
        match self {
            Self::Test => 1,
            Self::NudgeAfterMeeting
            | Self::WaterMidday
            | Self::WaterAfternoon
            | Self::WaterEvening => 3,
            Self::Comeback
            | Self::Weekly
            | Self::NudgeOnTheWay
            | Self::NudgeTinyVersion
            | Self::Meals => 4,
            Self::Question | Self::NudgeFirst | Self::NudgeComeback => 5,
            Self::NudgeBefore | Self::NudgeLast => 6,
            Self::NudgeAfter => 7,
        }
    }

    /// Whether it has words of its own below a note. The others share theirs.
    fn has_own_below_note(self) -> bool {
        matches!(self, Self::Comeback | Self::Weekly | Self::NudgeComeback)
    }
}

/// The last wording that went out, of each message by itself. The words below a note take turns
/// of their own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Wordings {
    alone: BTreeMap<Message, u8>,
    below_note: BTreeMap<Message, u8>,
    /// Of the words below a note that messages share.
    shared_below_note: u8,
}

impl Wordings {
    /// Gives a push that goes out now the wording whose turn it is. They come in order, so none
    /// comes again before all others did.
    pub(crate) fn take_next(&mut self, push: &mut Push) {
        let message = push.message;
        let below_note = push.note.is_some();
        let count = message.wordings(below_note);
        if count == FIRST {
            return;
        }
        let last = if !below_note {
            self.alone.entry(message).or_default()
        } else if message.has_own_below_note() {
            self.below_note.entry(message).or_default()
        } else {
            &mut self.shared_below_note
        };
        // There can have been more of them in the version before.
        *last = if *last < count { *last + 1 } else { FIRST };
        push.wording = *last;
    }
}
