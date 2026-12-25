//! The deliberately small ways to move, for when the way to the gym is too much. Each counts
//! exactly like a full session, so nothing keeps which one a check-in followed.

use serde::{Deserialize, Serialize};

/// An app that doesn't know a name can't read the screen it is in, so a new one can't simply be
/// sent to every app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TinyVersion {
    /// One episode of whatever the owner likes to watch, on the treadmill of the building's gym.
    TreadmillEpisode,
    /// Ten minutes, without going out.
    AtHome,
}

impl TinyVersion {
    /// In the order in which they are offered.
    pub const ALL: [Self; 2] = [Self::TreadmillEpisode, Self::AtHome];
}
