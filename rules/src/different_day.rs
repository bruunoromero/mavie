//! "Today is different": the rare answers to when the owner will move, one tap behind the times.

use crate::{Screen, Situation};
use jiff::Zoned;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DifferentDay {
    /// The owner won't move today.
    NotToday,
    /// Today is an Office Day.
    AtOffice,
    /// The owner moves already.
    AlreadyStarted,
}

impl Screen {
    /// What Mavie offers behind it, in order. Empty where they don't offer it at all: where they
    /// ask for no time, and after a Later, where the way back stands in its place.
    pub fn different_days(&self, now: &Zoned) -> Vec<DifferentDay> {
        use DifferentDay::{AlreadyStarted, AtOffice, NotToday};
        match self.situation(now) {
            // Its own offer is already how to start.
            Situation::Comeback => vec![NotToday, AtOffice],
            Situation::Question | Situation::Planned(_) => {
                vec![NotToday, AtOffice, AlreadyStarted]
            }
            _ => Vec::new(),
        }
    }
}
