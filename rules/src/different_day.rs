//! "Today is different": the rare answers to when the owner will move, one tap behind the times.

use crate::{Screen, Situation};
use jiff::Zoned;

impl Screen {
    /// Whether Mavie offers them: that the owner won't move today, is at the office, or has moved
    /// already. Not where they ask for no time, and not after a Later, where the way back stands
    /// in its place.
    pub fn can_be_different(&self, now: &Zoned) -> bool {
        matches!(
            self.situation(now),
            Situation::Comeback | Situation::Question | Situation::Planned(_)
        )
    }
}
