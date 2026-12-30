//! What the owner tracked in a Workout and the backend doesn't have yet. It is kept on the phone,
//! so that no signal, no expired session and no closed app loses it.
//!
//! Each Workout has its own key, because one can end and the next begin before the first is saved.

use crate::{
    clock::now,
    storage::{keys, read, remove, write},
};
use leptos::prelude::*;
use mavie_rules::{RunningWorkout, Screen, WorkoutId};

/// Followed by the id of the Workout.
const UNSAVED_KEY: &str = "unsaved_workout_";
/// Holds the last screen while a Workout runs, for when none can be loaded.
const SCREEN_KEY: &str = "workout_screen";

#[derive(Clone, Copy)]
pub struct Unsaved(RwSignal<Vec<RunningWorkout>>);

impl Unsaved {
    pub fn new() -> Self {
        let all = keys().filter(|key| key.starts_with(UNSAVED_KEY));
        Self(RwSignal::new(all.filter_map(|key| kept(&key)).collect()))
    }

    pub fn is_empty(self) -> bool {
        self.0.with(Vec::is_empty)
    }

    /// One that is to be saved next.
    pub fn next(self) -> Option<RunningWorkout> {
        self.0.with_untracked(|all| all.first().cloned())
    }

    pub fn keep(self, mut workout: RunningWorkout) {
        let key = key(workout.id);
        // Another window may have more.
        if let Some(kept) = kept(&key) {
            workout.take_later(&kept);
        }
        if let Ok(json) = serde_json::to_string(&workout) {
            write(&key, &json);
        }
        self.0.update(|all| {
            all.retain(|it| it.id != workout.id);
            all.push(workout);
        });
    }

    /// The backend took `saved`. What was tracked since then stays.
    pub fn settle(self, saved: &RunningWorkout) {
        self.drop_unless(saved.id, |it| it.is_ahead_of(saved));
    }

    /// The owner deleted it.
    pub fn forget(self, id: WorkoutId) {
        self.drop_unless(id, |_| false);
    }

    fn drop_unless(self, id: WorkoutId, stays: impl Fn(&RunningWorkout) -> bool) {
        let key = key(id);
        if kept(&key).is_some_and(|it| !stays(&it)) {
            remove(&key);
        }
        self.0
            .update(|all| all.retain(|it| it.id != id || stays(it)));
    }

    /// Brings `fresh` together with what isn't saved, and with where the owner is in `shown`, the
    /// Workout that the app showed until now.
    pub fn complete(self, fresh: &mut Screen, shown: Option<&RunningWorkout>) {
        self.0.with_untracked(|all| {
            for workout in all {
                fresh.go_on_with_workout(workout, true, &now());
            }
        });
        if let Some(shown) = shown {
            fresh.go_on_with_workout(shown, false, &now());
        }
    }

    /// The last screen, if the Workout in it still runs.
    pub fn last_screen(self) -> Option<Screen> {
        let mut screen: Screen = serde_json::from_str(&read(SCREEN_KEY)?).ok()?;
        self.complete(&mut screen, None);
        let now = now();
        (screen.is_for(&now) && screen.workout(&now).is_some()).then_some(screen)
    }
}

/// Keeps `screen` for [`Unsaved::last_screen`], if a Workout runs in it.
pub fn keep_screen(screen: &Screen) {
    match serde_json::to_string(screen) {
        Ok(json) if screen.workout(&now()).is_some() => write(SCREEN_KEY, &json),
        _ => forget_screen(),
    }
}

pub fn forget_screen() {
    remove(SCREEN_KEY);
}

fn key(id: WorkoutId) -> String {
    format!("{UNSAVED_KEY}{}", id.0)
}

fn kept(key: &str) -> Option<RunningWorkout> {
    serde_json::from_str(&read(key)?).ok()
}
