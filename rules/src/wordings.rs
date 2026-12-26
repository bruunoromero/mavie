//! Which wording of its message a push has.

use crate::{
    Message,
    MovementPlace::{Gym, Home, Outside, Treadmill},
    MovementPlaces, Push,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The first wording of every message.
pub(crate) const FIRST: u8 = 1;

impl Message {
    /// How many wordings it has, also with one of the owner's notes. `push` in
    /// `frontend/locales/` has the words of each. Some only fit certain places.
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
            Self::Weekly | Self::NudgeTinyVersion | Self::Meals => 4,
            Self::Question | Self::NudgeFirst | Self::NudgeOnTheWay | Self::Comeback => 5,
            Self::NudgeBefore | Self::NudgeComeback => 6,
            Self::NudgeLast => 7,
            Self::NudgeAfter => 8,
        }
    }

    /// Whether that wording of its own names no place but those of the owner. It goes by all of
    /// its words, also by those that a note stands in for. Every message has one that names none.
    fn fits(self, wording: u8, places: MovementPlaces) -> bool {
        match (self, wording) {
            (Self::NudgeAfter, 4) | (Self::NudgeOnTheWay, 2) => places.has(Gym),
            (Self::Comeback, 2) | (Self::NudgeComeback | Self::NudgeLast, 3) => {
                places.has(Treadmill)
            }
            (Self::Comeback, 3) | (Self::NudgeComeback, 2) => places.has(Home),
            (Self::NudgeAfter, 8)
            | (Self::NudgeOnTheWay | Self::Comeback, 5)
            | (Self::NudgeComeback, 6)
            | (Self::NudgeLast, 7) => places.has(Outside),
            // An episode or ten minutes, so there must be both.
            (Self::NudgeComeback, 1) => {
                places.has(Treadmill) && (places.has(Home) || places.has(Outside))
            }
            _ => true,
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
    /// Gives a push that goes out now the wording whose turn it is. They come in order, without
    /// those that don't fit the places, so none comes again before all others that fit did.
    pub(crate) fn take_next(&mut self, push: &mut Push, places: MovementPlaces) {
        let message = push.message;
        let with_note = push.note.is_some();
        let count = message.wordings(with_note);
        if count == FIRST {
            return;
        }
        let is_shared = with_note && !message.has_own_with_note();
        let last = if is_shared {
            &mut self.shared_below_note
        } else {
            self.own.entry(message).or_default()
        };
        // There can have been more of them in the version before.
        let after_last = (*last).min(count) + 1..=count;
        let mut in_turn = after_last.chain(FIRST..=count);
        let next = in_turn.find(|wording| is_shared || message.fits(*wording, places));
        *last = next.unwrap_or(FIRST);
        push.wording = *last;
    }
}
