//! A Workout: one time that the owner moves. It counts once they finish it. One that is forgotten
//! ends by itself, and counts only if something was tracked.

use crate::{
    Amount, AmountPart, Exercise, Habit,
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    Routine, RoutineExercise, RoutineId, Screen, State, Step, TenMinutes, Weight, celebrate,
    check_in, clock,
    counted::Counted,
    day_of, has_moved, later, skip, weight,
};
use jiff::{SignedDuration, Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// How long after its start, or after the last thing that was tracked, one is forgotten.
const FORGOTTEN_AFTER: SignedDuration = SignedDuration::from_hours(3);

/// Tells one Workout from the others. The app picks it at random when one starts, so that a
/// repeated request is still about the same one. It must fit in 53 bits, the most a JavaScript
/// number holds exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkoutId(pub u64);

/// The Routine that one started from, for the turn and for its name. All else that counts is in
/// the exercises, because the owner can change or delete the Routine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkoutRoutine {
    id: RoutineId,
    name: String,
}

/// One exercise of a Workout, with numbers of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkoutExercise {
    pub exercise: Exercise,
    /// What the Routine had for it at the start.
    pub amount: Amount,
    /// All of its sets, in order, with what was tracked of those that are done.
    pub sets: Vec<Option<TrackedSet>>,
    /// The last set of this exercise that was tracked before this Workout, from whatever Routine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_time: Option<TrackedSet>,
    /// Which set was done last, because one that was taken back can be done after a later one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_done: Option<usize>,
}

/// What the owner did in one set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackedSet {
    /// How many repetitions, seconds or minutes.
    pub count: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<Weight>,
}

impl WorkoutExercise {
    fn new(it: RoutineExercise, before: &Workouts) -> Self {
        let RoutineExercise { exercise, amount } = it;
        let sets = match amount {
            Amount::Repetitions { sets, .. } | Amount::Seconds { sets, .. } => sets,
            Amount::Minutes(_) => 1,
        };
        Self {
            amount,
            sets: vec![None; sets.into()],
            last_time: before.last_set(&exercise),
            last_done: None,
            exercise,
        }
    }

    /// What its sets are counted in.
    pub fn part(&self) -> AmountPart {
        match self.amount {
            Amount::Repetitions { .. } => AmountPart::Repetitions,
            Amount::Seconds { .. } => AmountPart::Seconds,
            Amount::Minutes(_) => AmountPart::Minutes,
        }
    }

    pub fn count_done(&self) -> usize {
        self.sets.iter().flatten().count()
    }

    /// Which set is to be done next, counted from 0.
    pub fn next_at(&self) -> Option<usize> {
        self.sets.iter().position(Option::is_none)
    }

    /// The one that was done last.
    fn last_set(&self) -> Option<TrackedSet> {
        let last = self.last_done.and_then(|at| *self.sets.get(at)?);
        last.or_else(|| self.sets.iter().flatten().last().copied())
    }

    /// What is filled in for that one. The Routine says how many, and never how much weight: that
    /// is of the set that was done last, also if it has none, and before that of last time.
    pub fn next_set(&self) -> Option<TrackedSet> {
        self.filled_in(self.next_at()?)
    }

    /// The same for any set. One that is done has what was tracked.
    pub fn filled_in(&self, set: usize) -> Option<TrackedSet> {
        if let Some(done) = self.sets.get(set)? {
            return Some(*done);
        }
        let count = match self.amount {
            Amount::Repetitions { repetitions, .. } => repetitions.into(),
            Amount::Seconds { seconds, .. } => seconds,
            Amount::Minutes(minutes) => minutes,
        };
        Some(TrackedSet {
            count,
            weight: self.last_set().or(self.last_time).and_then(|it| it.weight),
        })
    }

    /// `set` with one step less or more, or `None` where it goes no further.
    pub fn step(&self, set: TrackedSet, step: Step) -> Option<TrackedSet> {
        let count = self.part().next(set.count, step)?;
        Some(TrackedSet { count, ..set })
    }

    /// The same with its weight.
    pub fn step_weight(&self, set: TrackedSet, step: Step) -> Option<TrackedSet> {
        let weight = weight::next(set.weight, step)?;
        Some(TrackedSet { weight, ..set })
    }

    /// Whether a set can have a weight. Those of seconds and minutes never do.
    pub fn can_have_weight(&self) -> bool {
        self.part() == AmountPart::Repetitions
    }

    /// Whether the owner is asked for one for `set`. With body weight that begins once they added
    /// one.
    pub fn shows_weight(&self, set: usize) -> bool {
        let has_one = self.filled_in(set).is_some_and(|it| it.weight.is_some());
        self.can_have_weight() && (has_one || !self.exercise.is_bodyweight())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Workout {
    id: WorkoutId,
    /// The day it counts for, fixed at its start so that travelling can't move it.
    day: Date,
    started: Timestamp,
    /// When that day ends, fixed for the same reason.
    day_ends: Timestamp,
    finished: Option<Timestamp>,
    /// Whether it ended by itself.
    #[serde(default)]
    was_forgotten: bool,
    /// When something was last tracked that was new.
    #[serde(default)]
    tracked: Option<Timestamp>,
    #[serde(default)]
    routine: Option<WorkoutRoutine>,
    #[serde(default)]
    exercises: Vec<WorkoutExercise>,
    /// Which of them the owner was at when something was last tracked, counted from 0.
    #[serde(default)]
    at: usize,
}

impl Workout {
    /// When it ends by itself, unless the owner finished it.
    fn ends_at(&self) -> Timestamp {
        let last = self.tracked.unwrap_or(self.started);
        self.day_ends.min(last + FORGOTTEN_AFTER)
    }

    fn has_sets(&self) -> bool {
        has_sets(&self.exercises)
    }
}

fn has_sets(exercises: &[WorkoutExercise]) -> bool {
    exercises.iter().any(|it| it.count_done() > 0)
}

/// Those that are over, which are kept for good, and at most one that runs.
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

    /// When the running one ends by itself, unless the owner finishes it.
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.running().map(Workout::ends_at)
    }

    /// The Routines that they started from, the newest first.
    pub(crate) fn routines_started(&self) -> impl Iterator<Item = RoutineId> {
        let newest_first = self.0.iter().rev();
        newest_first.filter_map(|it| it.routine.as_ref().map(|routine| routine.id))
    }

    /// The newest of this exercise that was tracked.
    fn last_set(&self, exercise: &Exercise) -> Option<TrackedSet> {
        let newest_first = self.0.iter().rev().flat_map(|it| it.exercises.iter().rev());
        let mut same = newest_first.filter(|it| it.exercise == *exercise);
        same.find_map(WorkoutExercise::last_set)
    }

    /// Whether none runs at `at`, a time from now on, so that Mavie may call the owner to move.
    pub(crate) fn leave_free(&self, at: Timestamp) -> bool {
        self.running().is_none_or(|it| {
            // With a set, its day counts by then.
            let until = if it.has_sets() {
                it.day_ends
            } else {
                it.ends_at()
            };
            until <= at
        })
    }

    /// Those that make `day` count, the oldest first.
    pub(crate) fn counted_on(&self, day: Date) -> impl Iterator<Item = Counted> {
        let finished = self.0.iter();
        let finished = finished.filter(move |it| it.day == day && it.finished.is_some());
        finished.map(|it| Counted::Workout {
            id: it.id,
            has_sets: it.has_sets(),
            was_forgotten: it.was_forgotten,
        })
    }

    /// Leaves nothing of it. One that runs stays.
    pub(crate) fn undo(&mut self, id: WorkoutId) {
        self.0.retain(|it| it.id != id || it.finished.is_none());
    }
}

/// The owner moves now, whatever a skip or a Later said before.
pub(crate) fn start(state: &mut State, id: WorkoutId, routine: Option<Routine>, now: &Zoned) {
    if state.workouts.has(id) || state.workouts.running().is_some() {
        return;
    }
    skip::take_back(state, now);
    later::end(state, now);
    let (routine, exercises) = routine.map_or_else(Default::default, |it| {
        let Routine {
            id,
            name,
            exercises,
            ..
        } = it;
        let exercises = exercises.into_iter();
        let exercises = exercises.map(|it| WorkoutExercise::new(it, &state.workouts));
        (Some(WorkoutRoutine { id, name }), exercises.collect())
    });
    state.workouts.0.push(Workout {
        id,
        day: day_of(now),
        started: now.timestamp(),
        day_ends: clock::end_of_day(now),
        finished: None,
        was_forgotten: false,
        tracked: None,
        routine,
        exercises,
        at: 0,
    });
}

/// Takes what was tracked so far. One that is gone or finished stays as it is.
pub(crate) fn save(state: &mut State, saved: RunningWorkout, now: &Zoned) {
    let running = state.workouts.running_mut();
    if let Some(running) = running.filter(|it| it.id == saved.id)
        && running.exercises != saved.exercises
    {
        running.exercises = saved.exercises;
        running.at = saved.at;
        running.tracked = Some(now.timestamp());
    }
}

/// Finishes the one that runs, if it is this one. One that is gone is a check-in for `day`: the
/// owner says that they moved, and only their request was late. It changes nothing about one that
/// is over.
pub(crate) fn finish(state: &mut State, id: WorkoutId, day: Date, now: &Zoned) {
    if !state.workouts.has(id) {
        check_in(state, Habit::Movement, day, now);
        return;
    }
    let running = state.workouts.running().filter(|it| it.id == id);
    let Some(day) = running.map(|it| it.day) else {
        return;
    };
    if !has_moved(state, day) {
        celebrate(state, now);
    }
    if let Some(running) = state.workouts.running_mut() {
        running.finished = Some(now.timestamp());
    }
    later::end(state, now);
}

/// Leaves nothing of it. One that is finished stays.
pub(crate) fn discard(state: &mut State, id: WorkoutId) {
    let is_it = |it: &Workout| it.id == id && it.finished.is_none();
    state.workouts.0.retain(|it| !is_it(it));
}

/// Ends the running one if its time has come: with a set it counts for its day, and without one it
/// leaves nothing. Call it before anything else that happens or is shown `now`, because an alarm
/// can be late.
pub(crate) fn end_forgotten(state: &mut State, now: &Zoned) {
    let is_over = |it: &Workout| it.finished.is_none() && it.ends_at() <= now.timestamp();
    state.workouts.0.retain(|it| !is_over(it) || it.has_sets());
    if let Some(over) = state.workouts.running_mut().filter(|it| is_over(it)) {
        over.finished = Some(over.ends_at());
        over.was_forgotten = true;
        later::end(state, now);
    }
}

/// The running one, as the app sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningWorkout {
    pub id: WorkoutId,
    /// The day it counts for.
    pub day: Date,
    pub(crate) ends_at: Timestamp,
    routine: Option<WorkoutRoutine>,
    at: usize,
    /// In the order in which the owner does them. Without a Routine there are none.
    pub exercises: Vec<WorkoutExercise>,
}

impl RunningWorkout {
    pub(crate) fn has_sets(&self) -> bool {
        has_sets(&self.exercises)
    }

    /// What the Routine was called that it started from.
    pub fn routine_name(&self) -> Option<&str> {
        self.routine.as_ref().map(|it| it.name.as_str())
    }

    /// Which exercise the owner is at, counted from 0.
    pub fn current_at(&self) -> usize {
        self.at
    }

    /// `None` only without a Routine.
    pub fn current(&self) -> Option<&WorkoutExercise> {
        self.exercises.get(self.at)
    }

    /// The same at another exercise, if there is one.
    #[must_use]
    pub fn go_to(&self, at: usize) -> Self {
        let mut workout = self.clone();
        if at < workout.exercises.len() {
            workout.at = at;
        }
        workout
    }

    /// Which exercise still has a set to do: the current one, or else the first after it, or else
    /// the first of all. `None` once there is nothing left to track.
    pub fn next_open(&self) -> Option<usize> {
        let count = self.exercises.len();
        let mut in_order = (self.at..count).chain(0..self.at.min(count));
        in_order.find(|at| self.exercises[*at].next_at().is_some())
    }

    /// The same with the next set of the current exercise done. After its last one it is at the
    /// next that is open.
    #[must_use]
    pub fn with_set(&self, set: TrackedSet) -> Self {
        let mut workout = self.clone();
        let current = workout.exercises.get_mut(self.at);
        if let Some(current) = current
            && let Some(at) = current.next_at()
        {
            current.sets[at] = Some(set);
            current.last_done = Some(at);
            workout.at = workout.next_open().unwrap_or(self.at);
        }
        workout
    }

    /// The same with `set` of the current exercise, counted from 0, corrected or taken back. That
    /// changes no other.
    #[must_use]
    pub fn with_set_at(&self, set: usize, to: Option<TrackedSet>) -> Self {
        let mut workout = self.clone();
        let current = workout.exercises.get_mut(self.at);
        if let Some(current) = current
            && let Some(it) = current.sets.get_mut(set)
        {
            *it = to;
            if to.is_none() && current.last_done == Some(set) {
                current.last_done = None;
            }
        }
        workout
    }
}

pub(crate) fn shown(state: &State) -> Option<RunningWorkout> {
    let running = state.workouts.running()?;
    Some(RunningWorkout {
        id: running.id,
        day: running.day,
        ends_at: running.ends_at(),
        routine: running.routine.clone(),
        at: running.at,
        exercises: running.exercises.clone(),
    })
}

/// What stands first where the owner starts a Workout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Suggestion {
    /// The next one, or a tiny one in a Comeback.
    Routine(Routine),
    /// In a Comeback without a tiny Routine that fits: ten minutes, without a Routine.
    TenMinutes(TenMinutes),
    /// No Routine takes turns.
    Anything,
}

impl Screen {
    /// The Workout that runs, if there is one.
    pub fn workout(&self, now: &Zoned) -> Option<&RunningWorkout> {
        let running = self.workout.as_ref();
        running.filter(|it| it.ends_at > now.timestamp())
    }

    /// The Routine whose turn it is: the one after that of the newest Workout. `None` if none
    /// takes turns.
    pub fn next_routine(&self) -> Option<&Routine> {
        let id = self.next_routine?;
        self.routines.iter().find(|it| it.id == id)
    }

    /// What Mavie leads with when the owner is about to start.
    pub fn suggestion(&self) -> Suggestion {
        let is_comeback = self.comeback && !self.checked_in;
        if !is_comeback {
            let next = self.next_routine().cloned();
            return next.map_or(Suggestion::Anything, Suggestion::Routine);
        }
        let tiny = self.tiny_routine.and_then(|id| self.routine(id)).cloned();
        let sentence = || Suggestion::TenMinutes(TenMinutes::at(self.settings.movement_places));
        tiny.map_or_else(sentence, Suggestion::Routine)
    }

    /// All but the one that is suggested: the next one, the others in the order of the Workout
    /// Plan, and then the tiny ones.
    pub fn other_routines(&self) -> Vec<&Routine> {
        let suggestion = self.suggestion();
        let is_suggested =
            |it: &Routine| matches!(&suggestion, Suggestion::Routine(first) if first.id == it.id);
        let mut others: Vec<_> = self.routines.iter().collect();
        others.retain(|it| !is_suggested(it));
        others.sort_by_key(|it| (it.is_tiny, Some(it.id) != self.next_routine));
        others
    }

    /// Whether the app offers to start one, also when today counts already.
    pub fn can_start_workout(&self, now: &Zoned) -> bool {
        self.workout(now).is_none()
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
