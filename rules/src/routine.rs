//! The owner's Workout Plan: their Routines, each made by picking exercises.

use crate::{Amount, Exercise};
use serde::{Deserialize, Serialize};

/// Tells one Routine from the others. The app picks it at random when one is begun, so that a
/// repeated request to save it is still about the same one. It must fit in 53 bits, the most a
/// JavaScript number holds exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routine {
    pub id: RoutineId,
    pub name: String,
    /// In the order in which the owner does them, each at most once.
    pub exercises: Vec<RoutineExercise>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineExercise {
    pub exercise: Exercise,
    pub amount: Amount,
}

/// A Routine for which the owner is picking exercises.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineDraft {
    /// As it was before, without exercises for a new one.
    original: Routine,
    picked: Vec<Exercise>,
}

impl RoutineDraft {
    pub(crate) fn new(id: RoutineId, name: String) -> Self {
        let exercises = Vec::new();
        Self {
            original: Routine {
                id,
                name,
                exercises,
            },
            picked: Vec::new(),
        }
    }

    /// Begins to pick for a saved one.
    pub fn extend(routine: &Routine) -> Self {
        Self {
            original: routine.clone(),
            picked: routine
                .exercises
                .iter()
                .map(|it| it.exercise.clone())
                .collect(),
        }
    }

    pub fn has(&self, exercise: &Exercise) -> bool {
        self.picked.contains(exercise)
    }

    /// How many exercises are picked.
    pub fn count(&self) -> usize {
        self.picked.len()
    }

    /// Picks an exercise, or no longer does.
    pub fn toggle(&mut self, exercise: &Exercise) {
        if self.has(exercise) {
            self.picked.retain(|picked| picked != exercise);
        } else {
            self.picked.push(exercise.clone());
        }
    }

    /// The Routine with what is picked. What it had before comes first, in its order and with its
    /// numbers.
    pub fn wanted(&self) -> Routine {
        let before = &self.original.exercises;
        let kept = before.iter().filter(|it| self.has(&it.exercise)).cloned();
        let is_new = |it: &&Exercise| !before.iter().any(|had| had.exercise == **it);
        let added = self.picked.iter().filter(is_new);
        let added = added.map(|exercise| RoutineExercise {
            exercise: exercise.clone(),
            amount: exercise.amount(),
        });
        Routine {
            exercises: kept.chain(added).collect(),
            ..self.original.clone()
        }
    }

    /// Whether anything would be lost without it.
    pub fn is_changed(&self) -> bool {
        self.wanted() != self.original
    }
}

/// All Routines, the oldest first. A Routine with every exercise takes less than 5 kB, so nobody
/// taps together more than can be stored.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct WorkoutPlan(Vec<Routine>);

impl WorkoutPlan {
    pub(crate) fn write(&mut self, routine: Routine) {
        if routine.exercises.is_empty() {
            return;
        }
        match self.0.iter_mut().find(|it| it.id == routine.id) {
            Some(stored) => *stored = routine,
            None => self.0.push(routine),
        }
    }

    pub(crate) fn routines(&self) -> Vec<Routine> {
        self.0.clone()
    }

    /// Those that take turns, in order.
    fn in_turn(&self) -> impl Iterator<Item = &Routine> {
        self.0.iter()
    }

    /// The one after the first of `started` that still takes turns. Those are of the Workouts, the
    /// newest first.
    pub(crate) fn next(&self, mut started: impl Iterator<Item = RoutineId>) -> Option<RoutineId> {
        let ids: Vec<_> = self.in_turn().map(|it| it.id).collect();
        let newest = started.find_map(|id| ids.iter().position(|it| *it == id));
        let next = newest.map_or(0, |at| (at + 1) % ids.len());
        ids.get(next).copied()
    }
}

/// The name of a new Routine: the first of "A" to "Z", "AA", "AB" and so on that no other has.
pub(crate) fn free_name(routines: &[Routine], name: impl Fn(&str) -> String) -> String {
    let is_taken = |name: &String| {
        let name = name.to_lowercase();
        routines.iter().any(|it| it.name.to_lowercase() == name)
    };
    let names = (0..).map(|at| name(&letters(at)));
    let mut free = names.filter(|name| !is_taken(name));
    free.next().unwrap_or_default()
}

fn letters(at: u32) -> String {
    let last = char::from(b'A' + (at % 26) as u8);
    match at / 26 {
        0 => last.to_string(),
        before => letters(before - 1) + &last.to_string(),
    }
}
