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
    /// What Mavie offers behind it, in order. Empty where they ask for no time, and so don't
    /// offer it at all.
    pub fn different_days(&self, now: &Zoned) -> Vec<DifferentDay> {
        use DifferentDay::{AlreadyStarted, AtOffice, NotToday};
        let situation = self.situation(now);
        let picks_slot =
            situation == Situation::Question || !self.slots_to_change_to(now).is_empty();
        match situation {
            // Its own offer is already how to start.
            Situation::Comeback => vec![NotToday, AtOffice],
            _ if picks_slot => vec![NotToday, AtOffice, AlreadyStarted],
            _ => Vec::new(),
        }
    }
}
