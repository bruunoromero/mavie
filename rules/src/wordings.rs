//! Which wording of its message a push has.

use crate::{Message, Push};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The first wording of every message.
pub(crate) const FIRST: u8 = 1;

impl Message {
    /// How many wordings it has, also with one of the owner's notes. `push` in
    /// `frontend/locales/` has the words of each.
    pub fn wordings(self, with_note: bool) -> u8 {
        if with_note && !self.has_own_with_note() {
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

    /// Whether it has titles of its own above a note. The others share theirs.
    fn has_own_with_note(self) -> bool {
        matches!(self, Self::Comeback | Self::Weekly | Self::NudgeComeback)
    }
}

/// The last wording that went out, of each message by itself. One with titles of its own above a
/// note says nearly the same there, so it has one turn with and without.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Wordings {
    own: BTreeMap<Message, u8>,
    /// Of the titles above a note that messages share. They once stood below it, hence the name.
    shared_below_note: u8,
}

impl Wordings {
    /// Gives a push that goes out now the wording whose turn it is. They come in order, so none
    /// comes again before all others did.
    pub(crate) fn take_next(&mut self, push: &mut Push) {
        let message = push.message;
        let with_note = push.note.is_some();
        let count = message.wordings(with_note);
        if count == FIRST {
            return;
        }
        let last = if with_note && !message.has_own_with_note() {
            &mut self.shared_below_note
        } else {
            self.own.entry(message).or_default()
        };
        // There can have been more of them in the version before.
        *last = if *last < count { *last + 1 } else { FIRST };
        push.wording = *last;
    }
}
