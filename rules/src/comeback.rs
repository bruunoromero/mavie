//! The Comeback: what stands in place of the question on a Home Day in a Lapse, and the note that
//! it leads with.

use crate::{
    DayKind, State, absence, day_of, days,
    fuel::{FuelId, Notes},
    has_moved,
    nudge_notes::shorten,
    skip,
    turns::Turns,
    vacation,
};
use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// How many Home Days in a row without a check-in make a Lapse.
const LAPSE: usize = 3;

/// The notes that Comebacks led with.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ComebackNotes {
    turns: Turns,
    /// That of the last day with one, which keeps it whatever happens to other notes.
    last: Option<(Date, FuelId)>,
}

impl ComebackNotes {
    /// A strong note, or any if none is strong, and another one than the last time if there is
    /// one.
    fn on(&self, day: Date, notes: &Notes) -> Option<FuelId> {
        let kept = self.last.filter(|(of, id)| *of == day && notes.has(*id));
        let strong = notes.live().filter(|(_, strong)| *strong);
        let any = notes.live();
        kept.map(|(_, id)| id)
            .or_else(|| self.turns.next(strong.map(|(id, _)| id)))
            .or_else(|| self.turns.next(any.map(|(id, _)| id)))
    }
}

/// The note of today's Comeback, whether or not it is due.
pub(crate) fn note(state: &State, today: Date) -> Option<FuelId> {
    state.comeback_notes.on(today, &state.fuel)
}

/// The words of that note as a push carries them.
pub(crate) fn note_in_push(state: &State, today: Date) -> Option<String> {
    state.fuel.text(note(state, today)?).map(shorten)
}

/// Must come before any change of the notes, or today's could change too. In an Absence nobody
/// sees the note, so its turn waits for the Weekly Message, or for the owner.
pub(crate) fn remember_note(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if is_due(state, today) && !absence::is_absent(state, today) {
        take_note(state, today);
    }
}

/// Keeps the note for `today` and ends its turn.
pub(crate) fn take_note(state: &mut State, today: Date) {
    if let Some(note) = note(state, today) {
        state.comeback_notes.last = Some((today, note));
        state.comeback_notes.turns.take(note, &state.fuel);
    }
}

/// Whether `day` is a Home Day in a Lapse.
pub(crate) fn is_due(state: &State, day: Date) -> bool {
    days::kind(state, day) == DayKind::Home && is_in_lapse(state, day)
}

/// Goes by the days before `today` only, so nothing the owner does today changes it. Neither
/// Office Days nor days of Rest tell anything, and neither do those before Mavie could remember
/// all of that. A Vacation is a clean start, so none before its day back counts. There is no Lapse
/// during one either.
fn is_in_lapse(state: &State, today: Date) -> bool {
    let Some(first) = state.remembers_since else {
        return false;
    };
    let first = vacation::last_back(state).map_or(first, |back| back.max(first));
    today
        .series(-1.day())
        .skip(1)
        .take_while(|day| *day >= first && !has_moved(state, *day))
        .filter(|day| days::kind(state, *day) == DayKind::Home && !skip::is_resting(state, *day))
        .nth(LAPSE - 1)
        .is_some()
}
