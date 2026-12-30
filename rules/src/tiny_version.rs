//! The deliberately small way to move, for when all of it is too much. In a Comeback, Mavie
//! suggests one of the owner's tiny Routines, or ten minutes in one sentence if none of them fits
//! where the owner moves. It counts exactly like any other Workout.

use crate::{
    Amount, Exercise,
    MovementPlace::{self, Home, Outside, Treadmill},
    MovementPlaces, Routine, RoutineId, State,
};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// The tiny Routine that Mavie suggests on `today`, if one can be done where the owner moves.
/// They take turns by the days that had one, and that of the day stays until it no longer fits.
pub(crate) fn suggested(state: &State, today: Date) -> Option<&Routine> {
    let places = state.settings.movement_places;
    let fits = |it: &&Routine| it.is_tiny && is_possible(it, places);
    let all = state.workout_plan.all();
    let last = state.last_tiny.as_ref();
    let at = last.and_then(|last| all.iter().position(|it| it.id == last.routine));
    if last.is_some_and(|last| last.day == today)
        && let Some(kept) = at.map(|at| &all[at]).filter(fits)
    {
        return Some(kept);
    }
    let (before, after) = all.split_at(at.map_or(0, |at| at + 1));
    after.iter().chain(before).find(fits)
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

fn is_possible(routine: &Routine, places: MovementPlaces) -> bool {
    let fits = |exercise: &Exercise| {
        let mut all = MovementPlace::ALL.into_iter();
        all.any(|place| places.has(place) && exercise.is_possible_at(place))
    };
    routine.exercises.iter().all(|it| fits(&it.exercise))
}

/// The sentence for ten minutes, by what it names: only Movement Places, and no more than two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TenMinutes {
    EpisodeOrAtHome,
    EpisodeOrOutside,
    TreadmillEpisode,
    AtHomeOrOutside,
    AtHome,
    Outdoors,
    /// On any machine.
    AtGym,
}

impl TenMinutes {
    /// The gym only comes in place of all others, because getting there is what they save.
    pub(crate) fn at(places: MovementPlaces) -> Self {
        let has = |place| places.has(place);
        match (has(Treadmill), has(Home), has(Outside)) {
            (true, true, _) => Self::EpisodeOrAtHome,
            (true, false, true) => Self::EpisodeOrOutside,
            (true, false, false) => Self::TreadmillEpisode,
            (false, true, true) => Self::AtHomeOrOutside,
            (false, true, false) => Self::AtHome,
            (false, false, true) => Self::Outdoors,
            (false, false, false) => Self::AtGym,
        }
    }
}

/// What the words of a push may name about the suggestion of a day.
#[derive(Clone, Copy)]
pub(crate) struct Named {
    /// Also an episode, which goes with it.
    pub(crate) treadmill: bool,
    pub(crate) at_home: bool,
    pub(crate) walk_outside: bool,
    pub(crate) ten_minutes: bool,
}

impl Named {
    pub(crate) fn on(state: &State, today: Date) -> Self {
        let places = state.settings.movement_places;
        let Some(routine) = suggested(state, today) else {
            return Self::of_sentence(TenMinutes::at(places));
        };
        let all = |is: fn(&Exercise) -> bool| routine.exercises.iter().all(|it| is(&it.exercise));
        // Mavie doesn't know where the owner does one of their own.
        let is_for_home =
            |it: &Exercise| !matches!(it, Exercise::Own(_)) && it.is_possible_at(Home);
        let amounts = routine.exercises.iter().map(|it| it.amount);
        Self {
            treadmill: all(|it| *it == Exercise::Treadmill),
            at_home: places.has(Home) && all(is_for_home),
            walk_outside: places.has(Outside) && all(|it| *it == Exercise::Walk),
            ten_minutes: amounts.eq([Amount::Minutes(10)]),
        }
    }

    fn of_sentence(sentence: TenMinutes) -> Self {
        use TenMinutes::{
            AtGym, AtHome, AtHomeOrOutside, EpisodeOrAtHome, EpisodeOrOutside, Outdoors,
            TreadmillEpisode,
        };
        let (treadmill, at_home, walk_outside) = match sentence {
            EpisodeOrAtHome => (true, true, false),
            EpisodeOrOutside => (true, false, true),
            TreadmillEpisode => (true, false, false),
            AtHomeOrOutside => (false, true, true),
            AtHome => (false, true, false),
            Outdoors => (false, false, true),
            AtGym => (false, false, false),
        };
        Self {
            treadmill,
            at_home,
            walk_outside,
            ten_minutes: true,
        }
    }
}
