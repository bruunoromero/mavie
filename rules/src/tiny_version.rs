//! The deliberately small way to move, for when all of it is too much. In a Comeback, Mavie
//! suggests one of the owner's tiny Routines, or ten minutes in one sentence if there is none. It
//! counts exactly like any other Workout.

use crate::{Routine, RoutineId, State};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// The tiny Routine that Mavie suggests on `today`, if there is one. They take turns by the days
/// that had one, whatever their place, and that of the day stays for as long as it is tiny.
pub(crate) fn suggested(state: &State, today: Date) -> Option<&Routine> {
    let is_tiny = |it: &&Routine| it.is_tiny;
    let all = state.workout_plan.all();
    let last = state.last_tiny.as_ref();
    let at = last.and_then(|last| all.iter().position(|it| it.id == last.routine));
    if last.is_some_and(|last| last.day == today)
        && let Some(kept) = at.map(|at| &all[at]).filter(is_tiny)
    {
        return Some(kept);
    }
    let (before, after) = all.split_at(at.map_or(0, |at| at + 1));
    after.iter().chain(before).find(is_tiny)
}

/// The last one that a day with a Comeback had.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct LastTiny {
    day: Date,
    routine: RoutineId,
}

/// Keeps that of `today`, which ends its turn.
pub(crate) fn remember(state: &mut State, today: Date) {
    if let Some(routine) = suggested(state, today).map(|it| it.id) {
        let day = today;
        state.last_tiny = Some(LastTiny { day, routine });
    }
}
