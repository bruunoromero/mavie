//! The deliberately small way to move, for when all of it is too much: ten minutes, which Mavie
//! suggests in one sentence, with nothing to choose. It counts exactly like a full session, and
//! nothing keeps what it was.

use crate::{
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    Screen, State, day_of, has_moved, later, skip,
};
use jiff::{Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// The owner said that it is to be something smaller.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Shrunk {
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
    at: Timestamp,
}

/// Saying the same again changes nothing, not even when it was. Whatever a skip said before, the
/// owner moves now.
pub(crate) fn shrink(state: &mut State, now: &Zoned) {
    let day = day_of(now);
    skip::take_back(state, now);
    if shrunk_at(state, day).is_none() {
        let at = now.timestamp();
        state.tiny = Some(Shrunk { day, at });
    }
    later::end(state, now);
}

/// Leads back to where the owner was before, and to its nudges. After a check-in there is nothing
/// to take back.
pub(crate) fn take_back_shrink(state: &mut State, now: &Zoned) {
    if !has_moved(state, day_of(now)) {
        state.tiny = None;
    }
}

/// When the owner chose a Tiny Version on `day`, if they did. Also while something else matters
/// more, such as a check-in.
pub(crate) fn shrunk_at(state: &State, day: Date) -> Option<Timestamp> {
    let tiny = state.tiny.filter(|tiny| tiny.day == day)?;
    Some(tiny.at)
}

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
    /// others, because getting there is what they save.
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
