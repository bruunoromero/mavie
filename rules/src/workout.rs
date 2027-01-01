//! A Workout: one time that the owner moves. It counts once they finish it. One that is forgotten
//! ends by itself, and counts only if something was tracked.

use crate::{
    Action, Amount, AmountPart, Exercise, MovementPlace, Routine, RoutineExercise, RoutineId,
    Screen, State, Step, Weight, celebrate, clock, counted::Counted, day_of, has_moved, later,
    skip, weight,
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

/// The Routine that one started from, for the turn, its name and the picture. All else that
/// counts is in the exercises, because the owner can change or delete the Routine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct WorkoutRoutine {
    id: RoutineId,
    name: String,
    /// Left out for the gym, because every Workout is kept for good.
    #[serde(default, skip_serializing_if = "MovementPlace::is_default")]
    place: MovementPlace,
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
    /// When each of `sets` was last marked, corrected or taken back. So one that was taken back
    /// isn't one that another device never had.
    #[serde(default)]
    changed: Vec<Moment>,
    /// Which set was done last, and when, because one that was taken back can be done after a
    /// later one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_done: Option<(Moment, usize)>,
}

/// When the owner tapped, by the clock of their phone. Among devices the later tap counts, so one
/// is always later than all that the phone knew of. In milliseconds since 1970, which take less
/// room than a [`Timestamp`]: every Workout is kept for good.
type Moment = i64;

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
            changed: vec![0; sets.into()],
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
        let last = self.last_done.and_then(|(_, at)| *self.sets.get(at)?);
        last.or_else(|| self.sets.iter().flatten().last().copied())
    }

    fn changed_at(&self, set: usize) -> Moment {
        self.changed.get(set).copied().unwrap_or_default()
    }

    /// `set` must be one of `sets`.
    fn change(&mut self, set: usize, to: Option<TrackedSet>, at: Moment) {
        self.changed.resize(self.sets.len(), 0);
        self.changed[set] = at;
        self.sets[set] = to;
    }

    /// Takes every set that was changed later in `other`, and tells whether there was one.
    fn take_later(&mut self, other: &Self) -> bool {
        let mut has_later = false;
        for set in 0..self.sets.len().min(other.sets.len()) {
            let at = other.changed_at(set);
            if at > self.changed_at(set) {
                self.change(set, other.sets[set], at);
                has_later = true;
            }
        }
        self.last_done = self.last_done.max(other.last_done);
        has_later
    }

    /// What is filled in for a set, counted from 0. The Routine says how many, and never how much
    /// weight: that is of the set that was done last, also if it has none, and before that of last
    /// time. One that is done has what was tracked.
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

/// One as it is stored: what the app sees while it runs, and how it ended.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Workout {
    #[serde(flatten)]
    it: RunningWorkout,
    finished: Option<Timestamp>,
    /// Whether it ended by itself.
    #[serde(default)]
    was_forgotten: bool,
}

impl Workout {
    fn routine(&self) -> Option<RoutineId> {
        Some(self.it.routine.as_ref()?.id)
    }
}

/// Those that are over, which are kept for good, and at most one that runs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Workouts(Vec<Workout>);

impl Workouts {
    fn running(&self) -> Option<&Workout> {
        self.0.iter().find(|it| it.finished.is_none())
    }

    fn has(&self, id: WorkoutId) -> bool {
        self.0.iter().any(|stored| stored.it.id == id)
    }

    /// Puts it where it began, because the turn goes by the order.
    fn insert(&mut self, it: RunningWorkout, finished: Option<Timestamp>) {
        let place = self.0.partition_point(|all| all.it.started <= it.started);
        let workout = Workout {
            it,
            finished,
            was_forgotten: false,
        };
        self.0.insert(place, workout);
    }

    /// When the running one ends by itself, unless the owner finishes it.
    pub(crate) fn next_wake(&self) -> Option<Timestamp> {
        self.running().map(|stored| stored.it.ends_at())
    }

    /// The Routines that they started from, the newest first.
    pub(crate) fn routines_started(&self) -> impl Iterator<Item = RoutineId> {
        let newest_first = self.0.iter().rev();
        newest_first.filter_map(Workout::routine)
    }

    /// The same without the one that runs.
    pub(crate) fn routines_finished(&self) -> impl Iterator<Item = RoutineId> {
        let newest_first = self.0.iter().rev();
        let finished = newest_first.filter(|it| it.finished.is_some());
        finished.filter_map(Workout::routine)
    }

    /// The newest of this exercise that was tracked.
    fn last_set(&self, exercise: &Exercise) -> Option<TrackedSet> {
        let newest_first = self.0.iter().rev();
        let newest_first = newest_first.flat_map(|stored| stored.it.exercises.iter().rev());
        let mut same = newest_first.filter(|it| it.exercise == *exercise);
        same.find_map(WorkoutExercise::last_set)
    }

    /// Whether none runs at `at`, a time from now on, so that Mavie may call the owner to move.
    pub(crate) fn leave_free(&self, at: Timestamp) -> bool {
        self.running().is_none_or(|Workout { it, .. }| {
            // With a set, its day counts by then.
            let until = if it.has_sets() {
                it.day_ends
            } else {
                it.ends_at()
            };
            until <= at
        })
    }

    /// The days that they make count.
    pub(crate) fn counted_days(&self) -> impl Iterator<Item = Date> {
        let finished = self.0.iter().filter(|stored| stored.finished.is_some());
        finished.map(|stored| stored.it.day)
    }

    /// Those that make `day` count, the oldest first.
    pub(crate) fn counted_on(&self, day: Date) -> impl Iterator<Item = Counted> {
        let finished = self.0.iter();
        let finished =
            finished.filter(move |stored| stored.it.day == day && stored.finished.is_some());
        finished.map(|stored| Counted::Workout {
            id: stored.it.id,
            has_sets: stored.it.has_sets(),
            was_forgotten: stored.was_forgotten,
        })
    }
}

/// Those that the owner discarded or undid, and when they last did, so that nothing that arrives
/// late brings one back.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Deleted(Vec<(WorkoutId, Timestamp)>);

impl Deleted {
    fn at(&self, id: WorkoutId) -> Option<Timestamp> {
        let mut all = self.0.iter();
        all.find(|(it, _)| *it == id).map(|(_, at)| *at)
    }
}

/// Leaves nothing of one that `is_it`, at `at` or after the last change in it, because the clock of
/// a phone can be ahead. It needn't be there: what was tracked in it may still be on its way.
fn delete(state: &mut State, id: WorkoutId, at: Timestamp, is_it: fn(&Workout) -> bool) {
    let workouts = &mut state.workouts;
    let stored = workouts.0.iter().find(|it| it.it.id == id);
    let at = stored.map_or(at, |it| at.max(it.it.last_changed_at()));
    workouts.0.retain(|it| it.it.id != id || !is_it(it));
    if !workouts.has(id) {
        let deleted = &mut state.deleted_workouts.0;
        deleted.retain(|(it, _)| *it != id);
        deleted.push((id, at));
    }
}

/// Takes back one that made its day count. One that runs stays.
pub(crate) fn undo(state: &mut State, id: WorkoutId, now: &Zoned) {
    delete(state, id, now.timestamp(), |it| it.finished.is_some());
}

/// The owner moves now, whatever a skip or a Later said before.
pub(crate) fn start(state: &mut State, id: WorkoutId, routine: Option<Routine>, now: &Zoned) {
    let is_over = state.workouts.has(id) || state.deleted_workouts.at(id).is_some();
    if is_over || state.workouts.running().is_some() {
        return;
    }
    skip::take_back(state, now);
    later::end(state, now);
    let (routine, exercises) = routine.map_or_else(Default::default, |it| {
        let Routine {
            id,
            name,
            exercises,
            place,
            ..
        } = it;
        let exercises = exercises.into_iter();
        let exercises = exercises.map(|it| WorkoutExercise::new(it, &state.workouts));
        (
            Some(WorkoutRoutine { id, name, place }),
            exercises.collect(),
        )
    });
    let workout = RunningWorkout {
        id,
        day: day_of(now),
        started: now.timestamp(),
        day_ends: clock::end_of_day(now),
        routine,
        exercises,
        at: 0,
    };
    state.workouts.insert(workout, None);
}

/// Takes what was tracked so far, which can come long after. One that is finished stays so. One
/// that ended by itself goes on if these sets say that it hadn't, and counts for its day if not.
pub(crate) fn save(state: &mut State, saved: RunningWorkout, now: &Zoned) {
    let id = saved.id;
    let all = &mut state.workouts.0;
    let place = all.iter().position(|it| it.it.id == id);
    // It was gone when the owner finished it, so nobody knew what was in it.
    let is_bare = |it: &Workout| it.it.exercises.is_empty() && !saved.exercises.is_empty();
    match place {
        Some(place) if !is_bare(&all[place]) => {
            let stored = &mut all[place];
            if !stored.it.take_later(&saved) || !stored.was_forgotten {
                return;
            }
            stored.finished = None;
            stored.was_forgotten = false;
        }
        Some(place) => {
            let finished = all.remove(place).finished;
            state.workouts.insert(saved, finished);
            return;
        }
        // It ended without a set, as far as the backend knew.
        None => {
            let deleted = state.deleted_workouts.at(id);
            if saved.last_change() <= deleted.map_or(0, Timestamp::as_millisecond) {
                return;
            }
            state.workouts.insert(saved, None);
        }
    }
    let is_other = |it: &Workout| it.it.id != id && it.finished.is_none();
    let is_replaced = state.workouts.0.iter().any(is_other);
    end_by_itself(state, now, |it| it.it.id == id && is_replaced);
    end_forgotten(state, now);
}

/// Finishes the one that runs, if it is this one. One that is gone counts for `day` all the same:
/// the owner says that they moved, and only their request was late. It changes nothing about one
/// that is over.
pub(crate) fn finish(state: &mut State, id: WorkoutId, day: Date, now: &Zoned) {
    let at = now.timestamp();
    let running = state.workouts.running().filter(|it| it.it.id == id);
    let day = match running {
        Some(running) => running.it.day,
        None if state.workouts.has(id) => return,
        None => day,
    };
    if !has_moved(state, day) {
        celebrate(state, now);
    }
    end_later_on(state, day, now);
    match state.workouts.0.iter_mut().find(|it| it.it.id == id) {
        Some(running) => running.finished = Some(at),
        None => {
            let gone = RunningWorkout {
                id,
                day,
                started: at,
                day_ends: at,
                routine: None,
                at: 0,
                exercises: Vec::new(),
            };
            state.workouts.insert(gone, Some(at));
        }
    }
}

/// Leaves nothing of it. One that the owner finished stays. One that ended by itself doesn't: where
/// they discarded it, it still ran.
pub(crate) fn discard(state: &mut State, id: WorkoutId, last_change: Timestamp, now: &Zoned) {
    let at = now.timestamp().max(last_change);
    let is_it = |it: &Workout| it.finished.is_none() || it.was_forgotten;
    delete(state, id, at, is_it);
}

/// Ends the running one if its time has come: with a set it counts for its day, and without one it
/// leaves nothing. Call it before anything else that happens or is shown `now`, because an alarm
/// can be late.
pub(crate) fn end_forgotten(state: &mut State, now: &Zoned) {
    end_by_itself(state, now, |it| it.it.ends_at() <= now.timestamp());
}

fn end_by_itself(state: &mut State, now: &Zoned, is_over: impl Fn(&Workout) -> bool) {
    let is_over = |it: &Workout| it.finished.is_none() && is_over(it);
    let workouts = &mut state.workouts.0;
    workouts.retain(|it| !is_over(it) || it.it.has_sets());
    if let Some(over) = workouts.iter_mut().find(|it| is_over(it)) {
        over.finished = Some(over.it.ends_at().min(now.timestamp()));
        over.was_forgotten = true;
        let day = over.it.day;
        end_later_on(state, day, now);
    }
}

/// For a Workout of `day`, which can end long after that. It says nothing about the Later of
/// another day.
fn end_later_on(state: &mut State, day: Date, now: &Zoned) {
    if day == day_of(now) {
        later::end(state, now);
    }
}

/// The running one, as the app sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningWorkout {
    pub id: WorkoutId,
    /// The day it counts for.
    pub day: Date,
    started: Timestamp,
    /// When that day ends. Both are fixed at its start, so that travelling can't move them.
    day_ends: Timestamp,
    #[serde(default)]
    routine: Option<WorkoutRoutine>,
    /// Which exercise the owner is at. A new set brings along where it was done.
    #[serde(default)]
    at: usize,
    /// In the order in which the owner does them. Without a Routine there are none.
    #[serde(default)]
    pub exercises: Vec<WorkoutExercise>,
}

impl RunningWorkout {
    pub(crate) fn has_sets(&self) -> bool {
        self.exercises.iter().any(|it| it.count_done() > 0)
    }

    /// When something was last tracked, or 0.
    fn last_change(&self) -> Moment {
        let changed = self.exercises.iter().flat_map(|it| &it.changed);
        changed.copied().max().unwrap_or_default()
    }

    /// The same, or when it began.
    fn last_changed_at(&self) -> Timestamp {
        let last = Timestamp::from_millisecond(self.last_change());
        last.map_or(self.started, |it| it.max(self.started))
    }

    /// When it ends by itself, unless the owner finishes it.
    pub(crate) fn ends_at(&self) -> Timestamp {
        self.day_ends.min(self.last_changed_at() + FORGOTTEN_AFTER)
    }

    /// For a tap at `now`, after all that this one knows of.
    fn moment(&self, now: &Zoned) -> Moment {
        now.timestamp().as_millisecond().max(self.last_change() + 1)
    }

    /// What discards it.
    pub fn discard(&self) -> Action {
        Action::DiscardWorkout {
            id: self.id,
            last_change: self.last_changed_at(),
        }
    }

    /// Takes every set that was changed later in `other`, with where the owner was then, and tells
    /// whether there was one. In whichever order those of all devices come, they end up the same.
    pub fn take_later(&mut self, other: &Self) -> bool {
        let mut has_later = false;
        for (it, other) in self.exercises.iter_mut().zip(&other.exercises) {
            has_later |= it.take_later(other);
        }
        if has_later {
            self.at = other.at;
        }
        has_later
    }

    /// Whether something was tracked in it that `saved` doesn't have.
    pub fn is_ahead_of(&self, saved: &Self) -> bool {
        saved.clone().take_later(self)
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
    pub fn with_set(&self, set: TrackedSet, now: &Zoned) -> Self {
        let moment = self.moment(now);
        let mut workout = self.clone();
        let current = workout.exercises.get_mut(self.at);
        if let Some(current) = current
            && let Some(at) = current.next_at()
        {
            current.change(at, Some(set), moment);
            current.last_done = Some((moment, at));
            workout.at = workout.next_open().unwrap_or(self.at);
        }
        workout
    }

    /// The same with `set` of the current exercise, counted from 0, corrected or taken back. That
    /// changes no other.
    #[must_use]
    pub fn with_set_at(&self, set: usize, to: Option<TrackedSet>, now: &Zoned) -> Self {
        let moment = self.moment(now);
        let mut workout = self.clone();
        let current = workout.exercises.get_mut(self.at);
        if let Some(current) = current
            && set < current.sets.len()
        {
            current.change(set, to, moment);
        }
        workout
    }
}

pub(crate) fn shown(state: &State) -> Option<RunningWorkout> {
    state.workouts.running().map(|it| it.it.clone())
}

/// What stands first where the owner starts a Workout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Suggestion {
    /// The next one, or a tiny one in a Comeback.
    Routine(Routine),
    /// In a Comeback without a tiny Routine: ten minutes of anything.
    TenMinutes,
    /// No Routine takes turns.
    Anything,
}

impl Screen {
    /// The Workout that runs, if there is one.
    pub fn workout(&self, now: &Zoned) -> Option<&RunningWorkout> {
        let running = self.workout.as_ref();
        running.filter(|it| it.ends_at() > now.timestamp())
    }

    /// Brings together this new screen and the Workout as the phone `has` it, which may be ahead
    /// of the backend. One that the backend doesn't show runs on only if something `is_unsaved`,
    /// because the backend may not know that it does, or may even count it as ended.
    pub fn go_on_with_workout(&mut self, has: &RunningWorkout, is_unsaved: bool, now: &Zoned) {
        let is_ahead = is_unsaved && has.ends_at() > now.timestamp();
        if is_ahead && self.workout.is_none() && self.has_forgotten(has.id) {
            self.uncount_workout(has.id);
        }
        let counts = self.counts_workout(has.id);
        match &mut self.workout {
            Some(saved) if saved.id == has.id => {
                let is_new = saved.is_ahead_of(has);
                if !saved.take_later(has) && !is_new {
                    saved.at = has.at;
                }
            }
            None if is_unsaved && !counts => self.workout = Some(has.clone()),
            _ => {}
        }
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
        tiny.map_or(Suggestion::TenMinutes, Suggestion::Routine)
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

    /// Where the picture shows the one that runs: where its Routine was done when it began.
    pub fn workout_place(&self) -> MovementPlace {
        let routine = self.workout.as_ref().and_then(|it| it.routine.as_ref());
        routine.map(|it| it.place).unwrap_or_default()
    }
}
