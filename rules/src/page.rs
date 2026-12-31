//! The pages of the app, which a tapped push can open.

use serde::{Deserialize, Serialize};

/// A page of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Home,
    /// What the owner can set, and whether this phone allows pushes.
    Settings,
    /// Where the Host invites people and takes their access away. Nobody else sees it.
    Invitations,
    /// Where the owner deletes their account.
    DeleteAccount,
    /// The owner's Fuel notes.
    Fuel,
    /// Deleted Fuel notes that can still be restored.
    DeletedFuel,
    /// Where the owner writes one of them.
    WriteFuel,
    /// Where the owner sets the times of all pushes, those of the Movement Slots first.
    Times,
    /// The owner's Workout Plan.
    WorkoutPlan,
    /// One of its Routines. The app knows which.
    Routine,
    /// The numbers of one exercise in it.
    RoutineExercise,
    /// The home, where Mavie asks how the owner ate today. [`Screen::meals`] says whether it can
    /// be shown.
    Meals,
    /// What the owner sees while a Workout runs. Without one it is the home.
    Workout,
}

/// What follows the path of a [`Page`] in an address that a tapped push opened. Without it, the
/// app may go on with an unfinished note instead.
pub const FROM_PUSH: &str = "?tapped";

impl Page {
    /// Its path in the app's address. The service worker makes it from the name that the page
    /// has in JSON, so [`Page::at`] must find the page by that too.
    pub fn path(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Settings => "/settings",
            Self::Invitations => "/invitations",
            Self::DeleteAccount => "/delete_account",
            Self::Fuel => "/fuel",
            Self::DeletedFuel => "/deleted_fuel",
            Self::WriteFuel => "/write_fuel",
            Self::Times => "/times",
            Self::WorkoutPlan => "/workout_plan",
            Self::Routine => "/routine",
            Self::RoutineExercise => "/routine_exercise",
            Self::Meals => "/meals",
            Self::Workout => "/workout",
        }
    }

    /// Any other path is home.
    pub fn at(path: &str) -> Self {
        let pages = [
            Self::Settings,
            Self::Invitations,
            Self::DeleteAccount,
            Self::Fuel,
            Self::DeletedFuel,
            Self::WriteFuel,
            Self::Times,
            Self::WorkoutPlan,
            Self::Routine,
            Self::RoutineExercise,
            Self::Meals,
            Self::Workout,
        ];
        let page = pages
            .into_iter()
            .find(|page| page.path() == path.trim_end_matches('/'));
        page.unwrap_or(Self::Home)
    }
}
