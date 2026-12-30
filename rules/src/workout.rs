//! A Workout: one time that the owner moves. It counts only once they finish it, and one that is
//! forgotten disappears.

use crate::{
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    Screen, State, clock, day_of, later, skip,
};
use jiff::{SignedDuration, Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// How long after its start one is forgotten.
const FORGOTTEN_AFTER: SignedDuration = SignedDuration::from_hours(3);

/// Tells one Workout from the others. The app picks it at random when one starts, so that a
/// repeated request is still about the same one. It must fit in 53 bits, the most a JavaScript
/// number holds exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkoutId(pub u64);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Workout {
    id: WorkoutId,
    /// The day it counts for, fixed at its start so that travelling can't move it.
    day: Date,
    started: Timestamp,
    /// When that day ends, fixed for the same reason.
    day_ends: Timestamp,
    finished: Option<Timestamp>,
}

impl Workout {
    /// When it disappears, unless the owner finished it.
    fn ends_at(&self) -> Timestamp {
        self.day_ends.min(self.started + FORGOTTEN_AFTER)
    }
}

/// Those that the owner finished, which are kept for good, and at most one that runs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Workouts(Vec<Workout>);

impl Workouts {
    fn running(&self) -> Option<&Workout> {
        self.0.iter().find(|it| it.finished.is_none())
    }

    fn running_mut(&mut self) -> Option<&mut Workout> {
        self.0.iter_mut().find(|it| it.finished.is_none())
    }

    fn has(&self, id: WorkoutId) -> bool {
        self.0.iter().any(|it| it.id == id)
    }

    /// When the running one disappears, unless the owner finishes it.
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.running().map(Workout::ends_at)
    }

    /// Whether none runs at `at`, a time from now on, so that Mavie may call the owner to move.
    pub(crate) fn leave_free(&self, at: Timestamp) -> bool {
        self.running().is_none_or(|it| it.ends_at() <= at)
    }

    /// Removes the finished ones of `day`, whose check-in is taken back.
    pub(crate) fn remove_finished(&mut self, day: Date) {
        self.0.retain(|it| it.day != day || it.finished.is_none());
    }
}

/// The owner moves now, whatever a skip or a Later said before.
pub(crate) fn start(state: &mut State, id: WorkoutId, now: &Zoned) {
    if state.workouts.has(id) || state.workouts.running().is_some() {
        return;
    }
    skip::take_back(state, now);
    later::end(state, now);
    state.workouts.0.push(Workout {
        id,
        day: day_of(now),
        started: now.timestamp(),
        day_ends: clock::end_of_day(now),
        finished: None,
    });
}

/// Finishes the one that runs, if it is this one, and tells which day has a check-in now. One
/// that is gone counts too, for `day`: the owner says that they moved, and only their request was
/// late. `None` if it is finished already.
pub(crate) fn finish(state: &mut State, id: WorkoutId, day: Date, now: &Zoned) -> Option<Date> {
    if let Some(running) = state.workouts.running_mut().filter(|it| it.id == id) {
        running.finished = Some(now.timestamp());
        return Some(running.day);
    }
    (!state.workouts.has(id)).then_some(day)
}

/// Leaves nothing of it. One that is finished stays.
pub(crate) fn discard(state: &mut State, id: WorkoutId) {
    let is_it = |it: &Workout| it.id == id && it.finished.is_none();
    state.workouts.0.retain(|it| !is_it(it));
}

/// Call it before anything else that happens `now`, because an alarm can be late.
pub(crate) fn remove_forgotten(state: &mut State, now: &Zoned) {
    let is_over = |it: &Workout| it.finished.is_none() && it.ends_at() <= now.timestamp();
    state.workouts.0.retain(|it| !is_over(it));
}

/// The running one, as the app sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningWorkout {
    pub id: WorkoutId,
    /// The day it counts for.
    pub day: Date,
    pub(crate) ends_at: Timestamp,
}

pub(crate) fn shown(state: &State) -> Option<RunningWorkout> {
    let running = state.workouts.running()?;
    Some(RunningWorkout {
        id: running.id,
        day: running.day,
        ends_at: running.ends_at(),
    })
}

impl Screen {
    /// The Workout that runs, if there is one.
    pub fn workout(&self, now: &Zoned) -> Option<RunningWorkout> {
        self.workout.filter(|it| it.ends_at > now.timestamp())
    }

    /// Whether the app offers to start one: none runs, and today has no check-in yet.
    pub fn can_start_workout(&self, now: &Zoned) -> bool {
        self.workout(now).is_none() && !self.checked_in
    }

    /// Where the picture shows the one that runs: the first of these that the owner ticked.
    pub fn workout_place(&self) -> MovementPlace {
        let has = |place| self.settings.movement_places.has(place);
        if has(Gym) || has(Treadmill) {
            Gym
        } else if has(Outside) {
            Outside
        } else {
            Home
        }
    }
}
