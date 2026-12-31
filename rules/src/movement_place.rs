//! Where a Routine is done. Where Mavie stands while no Workout runs is something else, and up to
//! the app.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementPlace {
    /// Also of whatever was stored before Routines had a place.
    #[default]
    Gym,
    Home,
    Outside,
}

impl MovementPlace {
    /// In the order in which the owner sees them.
    pub const ALL: [Self; 3] = [Self::Gym, Self::Home, Self::Outside];

    pub(crate) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}
