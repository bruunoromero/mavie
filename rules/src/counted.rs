//! What makes a day count, and taking it back.

use crate::{Action, Habit, Screen, State, WorkoutId};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// One thing that makes a day count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Counted {
    /// The owner said that they moved without the app. It only counts on a day that nothing made
    /// count before, so it is always the first.
    CheckIn,
    Workout {
        id: WorkoutId,
        has_sets: bool,
        /// Whether it ended by itself, which is never celebrated.
        was_forgotten: bool,
    },
}

/// What can be taken back today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undo {
    pub action: Action,
    /// Whether sets that the owner tracked go with it, which the app must ask about.
    pub deletes_sets: bool,
    /// Whether today still counts afterwards.
    pub leaves_another: bool,
}

/// What makes `day` count, the oldest first.
pub(crate) fn on(state: &State, day: Date) -> Vec<Counted> {
    let mut check_ins = state.check_ins.iter();
    let check_in = check_ins.any(|it| it.habit == Habit::Movement && it.day == day);
    let check_in = check_in.then_some(Counted::CheckIn);
    check_in
        .into_iter()
        .chain(state.workouts.counted_on(day))
        .collect()
}

impl Screen {
    /// What undoing takes back now: the last thing that made today count.
    pub fn undo(&self) -> Option<Undo> {
        let (last, before) = self.counted.split_last()?;
        let (action, deletes_sets) = match *last {
            Counted::CheckIn => (Action::UndoCheckIn(self.habit), false),
            Counted::Workout { id, has_sets, .. } => (Action::UndoWorkout(id), has_sets),
        };
        Some(Undo {
            action,
            deletes_sets,
            leaves_another: !before.is_empty(),
        })
    }

    pub(crate) fn counts_workout(&self, id: WorkoutId) -> bool {
        self.workout_at(id).is_some()
    }

    /// Whether finishing that Workout made today count, and not something before it.
    pub(crate) fn began_with_workout(&self, id: WorkoutId) -> bool {
        // One that was gone when the owner finished it became a check-in.
        self.workout_at(id).is_none_or(|at| at == 0)
    }

    fn workout_at(&self, id: WorkoutId) -> Option<usize> {
        let is_it = |it: &Counted| matches!(it, Counted::Workout { id: it, .. } if *it == id);
        self.counted.iter().position(is_it)
    }

    /// The same screen once the Workout has ended by itself that ran when it was made, if that
    /// made its day count. So the app needs no backend to see it.
    pub fn after_forgotten(&self, now: &Zoned) -> Option<Self> {
        let workout = self.workout.as_ref()?;
        let counts = workout.has_sets() && workout.day == self.day && self.is_for(now);
        if !counts || workout.ends_at() > now.timestamp() {
            return None;
        }
        let mut screen = self.clone();
        screen.workout = None;
        screen.days_moved += usize::from(!self.checked_in);
        screen.checked_in = true;
        screen.counted.push(Counted::Workout {
            id: workout.id,
            has_sets: true,
            was_forgotten: true,
        });
        Some(screen)
    }
}
