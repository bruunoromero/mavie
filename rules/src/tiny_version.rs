//! The deliberately small way to move, for when the way there is too much: ten minutes, which Mavie
//! suggests in one sentence, with nothing to choose. It counts exactly like a full session, and
//! nothing keeps what it was.

use crate::{
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    Screen,
};

/// What the sentence names: only Movement Places, and no more than two of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TinyVersion {
    EpisodeOrAtHome,
    EpisodeOrOutside,
    TreadmillEpisode,
    AtHomeOrOutside,
    AtHome,
    Outdoors,
    /// On any machine.
    AtGym,
}

impl TinyVersion {
    /// Where the picture shows it, which is the first that it names.
    pub fn place(self) -> MovementPlace {
        match self {
            Self::EpisodeOrAtHome | Self::EpisodeOrOutside | Self::TreadmillEpisode => Treadmill,
            Self::AtHomeOrOutside | Self::AtHome => Home,
            Self::Outdoors => Outside,
            Self::AtGym => Gym,
        }
    }
}

impl Screen {
    /// What Mavie suggests when it is to be something smaller. The gym only comes in place of all
    /// others, because the way there is what they save.
    pub fn tiny_version(&self) -> TinyVersion {
        let has = |place| self.settings.movement_places.has(place);
        match (has(Treadmill), has(Home), has(Outside)) {
            (true, true, _) => TinyVersion::EpisodeOrAtHome,
            (true, false, true) => TinyVersion::EpisodeOrOutside,
            (true, false, false) => TinyVersion::TreadmillEpisode,
            (false, true, true) => TinyVersion::AtHomeOrOutside,
            (false, true, false) => TinyVersion::AtHome,
            (false, false, true) => TinyVersion::Outdoors,
            (false, false, false) => TinyVersion::AtGym,
        }
    }
}
