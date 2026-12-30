//! Which wording of its message a push has.

use crate::{
    Message,
    MovementPlace::{Gym, Outside, Treadmill},
    MovementPlaces, Push,
    tiny_version::Named,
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
            Self::NudgeAfterLater
            | Self::WaterMidday
            | Self::WaterAfternoon
            | Self::WaterEvening => 3,
            Self::Weekly | Self::Meals => 4,
            Self::Question | Self::NudgeFirst | Self::Comeback => 5,
            Self::NudgeBefore | Self::NudgeComeback => 6,
            Self::NudgeLast => 7,
            Self::NudgeAfter => 8,
        }
    }

    /// Whether that wording of its own names no place but those of the owner, and in a Comeback
    /// nothing that its suggestion isn't. It goes by all of its words, also by those that a note
    /// stands in for. Every message has two that always fit.
    fn fits(self, wording: u8, places: MovementPlaces, tiny: Named) -> bool {
        match (self, wording) {
            (Self::NudgeAfter, 4) => places.has(Gym),
            (Self::NudgeLast, 3) => places.has(Treadmill),
            (Self::NudgeAfter, 8) | (Self::NudgeLast, 7) => places.has(Outside),
            (Self::Comeback, 2) | (Self::NudgeComeback, 3) => tiny.treadmill,
            (Self::NudgeComeback, 1) => tiny.treadmill && tiny.ten_minutes,
            (Self::Comeback, 3) | (Self::NudgeComeback, 2) => tiny.at_home && tiny.ten_minutes,
            (Self::Comeback, 5) => tiny.walk_outside && tiny.ten_minutes,
            (Self::NudgeComeback, 6) => tiny.walk_outside,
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
    /// Of the titles above a note that messages share.
    shared_above_note: u8,
}

impl Wordings {
    /// Gives a push that goes out now the wording whose turn it is. They come in order, without
    /// those that don't fit the places, so none comes again before all others that fit did.
    pub(crate) fn take_next(&mut self, push: &mut Push, places: MovementPlaces, tiny: Named) {
        let message = push.message;
        let with_note = push.note.is_some();
        let count = message.wordings(with_note);
        let is_shared = with_note && !message.has_own_with_note();
        let last = if is_shared {
            &mut self.shared_above_note
        } else {
            self.own.entry(message).or_default()
        };
        // There can have been more of them when that was stored.
        let after_last = (*last).min(count) + 1..=count;
        let mut in_turn = after_last.chain(FIRST..=count);
        let next = in_turn.find(|wording| is_shared || message.fits(*wording, places, tiny));
        *last = next.unwrap_or(FIRST);
        push.wording = *last;
    }
}
