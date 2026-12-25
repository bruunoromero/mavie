//! What the owner watches on the treadmill.

use serde::{Deserialize, Serialize};

/// More would be a slip, and hard to read on the home.
const LAST_EPISODE: u32 = 9_999;

/// An anime, and where the owner is in it. It belongs to no day.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anime {
    pub name: String,
    pub next_episode: u32,
}

impl Anime {
    /// In characters. A longer name is cut.
    pub const LONGEST_NAME: usize = 60;

    /// Reads what the owner typed, or gives `None` if it can't be saved. Without a number, they
    /// begin with the first episode.
    pub fn typed(name: &str, episode: &str) -> Option<Self> {
        let next_episode = match episode.trim() {
            "" => 1,
            number => number.parse().ok()?,
        };
        let name = name.to_owned();
        Self { name, next_episode }.tidy()
    }

    /// The same once the owner watched the episode. It is told as a whole instead of counted on,
    /// so that a repeated request skips no episode.
    pub fn at_next_episode(&self) -> Self {
        Self {
            name: self.name.clone(),
            next_episode: self.next_episode.saturating_add(1).min(LAST_EPISODE),
        }
    }

    /// As it is remembered, or `None` if it makes no sense.
    pub(crate) fn tidy(&self) -> Option<Self> {
        let line = self.name.split_whitespace().collect::<Vec<_>>().join(" ");
        let name: String = line.chars().take(Self::LONGEST_NAME).collect();
        let name = name.trim_end().to_owned();
        let next_episode = self.next_episode;
        let is_fine = !name.is_empty() && (1..=LAST_EPISODE).contains(&next_episode);
        is_fine.then_some(Self { name, next_episode })
    }
}
