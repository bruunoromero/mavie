//! The deliberately small ways to move, for when the way there is too much. Each counts exactly
//! like a full session, so nothing keeps which one a check-in followed.

use crate::{MovementPlace, MovementPlaces, Screen};
use serde::{Deserialize, Serialize};

/// An app that doesn't know a name can't read the screen it is in. So the last two have a field of
/// their own, [`Screen::newer_tiny`], and each later one needs yet another: apps that read this
/// field know only these four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TinyVersion {
    /// One episode of whatever the owner likes to watch, on the treadmill.
    TreadmillEpisode,
    /// Ten minutes, without going out.
    AtHome,
    /// Ten minutes, wherever the owner likes to walk.
    WalkOutside,
    /// Ten minutes on any machine.
    AtGym,
}

impl TinyVersion {
    /// In the order in which they are offered.
    pub const ALL: [Self; 4] = [
        Self::TreadmillEpisode,
        Self::AtHome,
        Self::WalkOutside,
        Self::AtGym,
    ];

    /// Where the owner does it.
    pub fn place(self) -> MovementPlace {
        match self {
            Self::TreadmillEpisode => MovementPlace::Treadmill,
            Self::AtHome => MovementPlace::Home,
            Self::WalkOutside => MovementPlace::Outside,
            Self::AtGym => MovementPlace::Gym,
        }
    }

    /// Whether even the oldest app that knows any can read it.
    pub(crate) fn is_known_to_every_app(self) -> bool {
        matches!(self, Self::TreadmillEpisode | Self::AtHome)
    }
}

impl MovementPlaces {
    /// Three at most. The one at the gym only comes in place of all others, because the way there
    /// is what they save.
    fn tiny_versions(&self) -> Vec<TinyVersion> {
        let is_offered = |tiny: &TinyVersion| *tiny != TinyVersion::AtGym && self.has(tiny.place());
        let offered: Vec<_> = TinyVersion::ALL.into_iter().filter(is_offered).collect();
        if offered.is_empty() {
            return vec![TinyVersion::AtGym];
        }
        offered
    }
}

impl Screen {
    /// What Mavie offers when it is to be something smaller. There is always one.
    pub fn tiny_versions(&self) -> Vec<TinyVersion> {
        self.settings.movement_places.tiny_versions()
    }

    /// The one that the owner chose today in place of the way there, whether or not its place is
    /// still ticked.
    pub(crate) fn chosen_tiny(&self) -> Option<TinyVersion> {
        self.tiny.or(self.newer_tiny)
    }
}
