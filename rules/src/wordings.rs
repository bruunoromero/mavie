//! Which wording of its message a push has.

use crate::{
    Amount, Exercise, Message,
    MovementPlace::{Home, Outside},
    Push, Routine, State, tiny_version,
};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The first wording of every message.
pub(crate) const FIRST: u8 = 1;

impl Message {
    /// How many wordings it has, also with one of the owner's notes. `push` in
    /// `frontend/locales/` has the words of each. Some only fit certain Routines.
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
            Self::NudgeFirst | Self::Comeback => 5,
            Self::NudgeBefore | Self::NudgeLast | Self::NudgeComeback => 6,
            Self::NudgeAfter => 9,
        }
    }

    /// Whether that wording of its own names nothing that the Routine it is `about` isn't. It goes
    /// by all of its words, also by those that a note stands in for. Every message has two that
    /// always fit.
    fn fits(self, wording: u8, about: Option<&Routine>) -> bool {
        let is_at = |place| about.is_some_and(|it| it.place == place);
        let is_only = |exercise| {
            let mut all = about.into_iter().flat_map(|it| &it.exercises);
            about.is_some() && all.all(|it| it.exercise == exercise)
        };
        let is_walk = is_at(Outside) && is_only(Exercise::Walk);
        let is_ten_minutes = about.is_some_and(|it| {
            let amounts = it.exercises.iter().map(|it| it.amount);
            amounts.eq([Amount::Minutes(10)])
        });
        match (self, wording) {
            (Self::NudgeAfter, 9) => is_at(Home),
            (Self::NudgeAfter, 8) | (Self::NudgeLast, 3) | (Self::NudgeComeback, 6) => is_walk,
            (Self::Comeback, 2) | (Self::NudgeComeback, 3) => is_only(Exercise::Treadmill),
            (Self::NudgeComeback, 1) => is_only(Exercise::Treadmill) && is_ten_minutes,
            (Self::Comeback, 3) | (Self::NudgeComeback, 2) => is_at(Home) && is_ten_minutes,
            (Self::Comeback, 5) => is_walk && is_ten_minutes,
            _ => true,
        }
    }

    /// Whether that wording speaks of moving, which Mavie keeps to themselves until the owner said
    /// when they move.
    fn speaks_of_moving(self, wording: u8) -> bool {
        matches!((self, wording), (Self::Weekly, 1 | 4))
    }

    /// Whether it has titles of its own above a note. The others share theirs.
    fn has_own_with_note(self) -> bool {
        matches!(self, Self::Comeback | Self::Weekly | Self::NudgeComeback)
    }
}

/// The Routine that the pushes with this message are about: what Mavie suggests on `today`.
pub(crate) fn about(state: &State, message: Message, today: Date) -> Option<Routine> {
    if matches!(message, Message::Comeback | Message::NudgeComeback) {
        return tiny_version::suggested(state, today).cloned();
    }
    let next = state.workout_plan.next(state.workouts.routines_started())?;
    let mut all = state.workout_plan.all().iter();
    all.find(|it| it.id == next).cloned()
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
    /// those that don't fit the Routine it is `about`, so none comes again before all
    /// others that fit did.
    pub(crate) fn take_next(&mut self, push: &mut Push, about: Option<&Routine>, knows_week: bool) {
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
        let fits = |it| message.fits(it, about) && (knows_week || !message.speaks_of_moving(it));
        let next = in_turn.find(|wording| is_shared || fits(*wording));
        *last = next.unwrap_or(FIRST);
        push.wording = *last;
    }
}
