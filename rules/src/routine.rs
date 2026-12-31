//! The owner's Workout Plan: their Routines, each made by picking exercises.

use crate::{Amount, Exercise, MovementPlace};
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
    /// Whether it is for hard days. Any number can be, and none of them takes turns.
    #[serde(default)]
    pub is_tiny: bool,
    /// Where the owner does it. It takes no exercise out that doesn't fit.
    #[serde(default)]
    pub place: MovementPlace,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineExercise {
    pub exercise: Exercise,
    pub amount: Amount,
}

impl Routine {
    /// The longest name that the app takes, in the units that browsers count.
    pub const NAME_FITS: u16 = 40;

    /// The same under another name, or `None` if that is blank.
    pub fn renamed(&self, name: &str) -> Option<Self> {
        let name = name.trim().to_owned();
        (!name.is_empty()).then(|| Self {
            name,
            ..self.clone()
        })
    }

    pub fn with_amount(&self, exercise: &Exercise, amount: Amount) -> Self {
        let mut routine = self.clone();
        let mut all = routine.exercises.iter_mut();
        if let Some(it) = all.find(|it| it.exercise == *exercise) {
            it.amount = amount;
        }
        routine
    }

    /// The same without `exercise`, or `None` if that is the last one: then the Routine can only be
    /// deleted.
    pub fn without(&self, exercise: &Exercise) -> Option<Self> {
        let mut routine = self.clone();
        routine.exercises.retain(|it| it.exercise != *exercise);
        (!routine.exercises.is_empty()).then_some(routine)
    }

    /// The same with `exercise` in another place, counted from 0.
    pub fn with_moved(&self, exercise: &Exercise, to: usize) -> Self {
        let mut routine = self.clone();
        let all = &mut routine.exercises;
        if let Some(from) = all.iter().position(|it| it.exercise == *exercise) {
            let moved = all.remove(from);
            all.insert(to.min(all.len()), moved);
        }
        routine
    }
}

/// What the owner makes of a Routine. It holds only as long as that is still like `before`, so that
/// it never undoes in silence what another device changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineChange {
    /// `None` for a new one.
    pub before: Option<Routine>,
    pub after: Routine,
}

/// A Routine for which the owner is picking exercises.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineDraft {
    /// As it was before, without exercises for a new one.
    original: Routine,
    picked: Vec<Exercise>,
    #[serde(default)]
    place: MovementPlace,
    /// What was picked since the place was chosen, but no longer is. It stays in the list, so that
    /// no row vanishes below a finger.
    #[serde(default)]
    tapped_away: Vec<Exercise>,
}

impl RoutineDraft {
    pub(crate) fn new(id: RoutineId, name: String) -> Self {
        let exercises = Vec::new();
        Self {
            original: Routine {
                id,
                name,
                exercises,
                is_tiny: false,
                place: MovementPlace::default(),
            },
            picked: Vec::new(),
            place: MovementPlace::default(),
            tapped_away: Vec::new(),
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
            place: routine.place,
            tapped_away: Vec::new(),
        }
    }

    pub fn id(&self) -> RoutineId {
        self.original.id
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
            self.tapped_away.push(exercise.clone());
        } else {
            self.picked.push(exercise.clone());
            self.tapped_away.retain(|it| it != exercise);
        }
    }

    pub fn place(&self) -> MovementPlace {
        self.place
    }

    pub fn choose_place(&mut self, place: MovementPlace) {
        if place != self.place {
            self.place = place;
            self.tapped_away.clear();
        }
    }

    /// The list to pick from: what fits the place, and what was picked whatever the place. `own`
    /// are those of the owner's own.
    pub fn shown(&self, own: &[Exercise]) -> Vec<Exercise> {
        let is_shown = |it: &&Exercise| {
            it.is_possible_at(self.place) || self.has(it) || self.tapped_away.contains(it)
        };
        let all = own.iter().chain(Exercise::ALL);
        all.filter(is_shown).cloned().collect()
    }

    /// The Routine with what is picked, at its place. What it had before comes first, in its order
    /// and with its numbers.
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
            place: self.place,
            ..self.original.clone()
        }
    }

    /// What saves it.
    pub fn change(&self) -> RoutineChange {
        let is_new = self.original.exercises.is_empty();
        RoutineChange {
            before: (!is_new).then(|| self.original.clone()),
            after: self.wanted(),
        }
    }

    /// Whether anything would be lost without it, which isn't so for the place of nothing.
    pub fn is_changed(&self) -> bool {
        let wanted = self.wanted();
        let is_empty = wanted.exercises.is_empty() && self.original.exercises.is_empty();
        !is_empty && wanted != self.original
    }

    /// The same for what the Routine is by now: `stored`, or gone. `None` if nothing is left to do.
    pub(crate) fn go_on(self, stored: Option<&Routine>) -> Option<Self> {
        let is_new = self.original.exercises.is_empty();
        let before = (!is_new).then_some(&self.original);
        if stored == before {
            return Some(self);
        }
        let is_changed = self.is_changed();
        let Some(stored) = stored else {
            // Whoever deleted it didn't know what is picked here.
            let original = Routine {
                exercises: Vec::new(),
                ..self.original.clone()
            };
            return is_changed.then_some(Self { original, ..self });
        };
        if is_changed && *stored == self.wanted() {
            return None;
        }
        let had = |exercise: &Exercise| {
            self.original
                .exercises
                .iter()
                .any(|it| it.exercise == *exercise)
        };
        let mut draft = Self::extend(stored);
        if self.place != self.original.place {
            draft.place = self.place;
        }
        if self.place == draft.place {
            draft.tapped_away.clone_from(&self.tapped_away);
        }
        draft.picked.retain(|it| self.has(it) || !had(it));
        for exercise in &self.picked {
            if !had(exercise) && !draft.has(exercise) {
                draft.picked.push(exercise.clone());
            }
        }
        Some(draft)
    }
}

/// All Routines, the oldest first. A Routine with every exercise takes less than 5 kB, so nobody
/// taps together more than can be stored.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct WorkoutPlan(Vec<Routine>);

/// The name of the tiny one that is there from the start. It is stored like one that the owner
/// typed, so it isn't among the words of the app.
const FIRST_TINY: &str = "10 min de esteira";

/// What every owner starts with, also one whose state was stored before there was a plan.
impl Default for WorkoutPlan {
    fn default() -> Self {
        let exercise = Exercise::Treadmill;
        Self(vec![Routine {
            id: RoutineId(0),
            name: FIRST_TINY.to_owned(),
            exercises: vec![RoutineExercise {
                amount: exercise.amount(),
                exercise,
            }],
            is_tiny: true,
            place: MovementPlace::Gym,
        }])
    }
}

impl WorkoutPlan {
    pub(crate) fn write(&mut self, change: RoutineChange) {
        let RoutineChange { before, after } = change;
        if after.exercises.is_empty() || after.name.trim().is_empty() {
            return;
        }
        match (self.0.iter_mut().find(|it| it.id == after.id), before) {
            (Some(stored), Some(before)) if *stored == before => *stored = after,
            (None, None) => self.0.push(after),
            _ => {}
        }
    }

    pub(crate) fn delete(&mut self, routine: &Routine) {
        self.0.retain(|it| it != routine);
    }

    pub(crate) fn all(&self) -> &[Routine] {
        &self.0
    }

    /// Whether there is one that isn't for hard days.
    pub(crate) fn has_turns(&self) -> bool {
        self.in_turn().next().is_some()
    }

    /// Those that take turns, in order.
    fn in_turn(&self) -> impl Iterator<Item = &Routine> {
        self.0.iter().filter(|it| !it.is_tiny)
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
