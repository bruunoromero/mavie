//! Where the owner moves. Mavie only suggests what they can do there. Where Mavie stands in the
//! picture is something else, and up to the app.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementPlace {
    Gym,
    /// Wherever it stands.
    Treadmill,
    Home,
    Outside,
}

impl MovementPlace {
    /// In the order in which the settings show them.
    pub const ALL: [Self; 4] = [Self::Gym, Self::Treadmill, Self::Home, Self::Outside];
}

/// Those that the owner ticked, which is at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MovementPlaces {
    gym: bool,
    treadmill: bool,
    home: bool,
    outside: bool,
}

impl Default for MovementPlaces {
    fn default() -> Self {
        Self {
            gym: true,
            treadmill: true,
            home: true,
            outside: false,
        }
    }
}

impl MovementPlaces {
    pub fn has(&self, place: MovementPlace) -> bool {
        match place {
            MovementPlace::Gym => self.gym,
            MovementPlace::Treadmill => self.treadmill,
            MovementPlace::Home => self.home,
            MovementPlace::Outside => self.outside,
        }
    }

    pub(crate) fn has_any(&self) -> bool {
        MovementPlace::ALL.into_iter().any(|place| self.has(place))
    }

    pub(crate) fn set(&mut self, place: MovementPlace, is_on: bool) {
        *match place {
            MovementPlace::Gym => &mut self.gym,
            MovementPlace::Treadmill => &mut self.treadmill,
            MovementPlace::Home => &mut self.home,
            MovementPlace::Outside => &mut self.outside,
        } = is_on;
    }
}
