//! What older versions knew of the Boredom Question, "What got boring?". Mavie doesn't ask it any
//! more. Only an answer that changes a setting still does so, on the day of an update.

use crate::{Setting, State, Theme, proposal, settings};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// What only an older app still sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoredomAnswer {
    Close,
    Times,
    /// See [`Settings::note_in_every_nudge`](crate::Settings::note_in_every_nudge).
    NoteInEveryNudge(bool),
    WriteNote,
    Anime,
    Theme(Theme),
}

/// Changes nothing if the question doesn't stand any more, such as when a request is repeated.
pub(crate) fn answer(state: &mut State, answer: BoredomAnswer, now: &Zoned) {
    if !proposal::take_answer_to_boredom(state, now) {
        return;
    }
    if let BoredomAnswer::NoteInEveryNudge(in_every) = answer {
        settings::change(state, Setting::NoteInEveryNudge(in_every), now);
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Boredom {
    unanswered: BTreeSet<Date>,
    nudged: Option<NudgedDay>,
    last_asked: Option<Date>,
    is_put_off: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct NudgedDay {
    day: Date,
    is_settled: bool,
}
