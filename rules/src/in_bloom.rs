//! What the flowers of this week say in words. The hill itself shows them.

use crate::Screen;
use std::cmp::Ordering;

/// How many flowers are in bloom, one for each day of this week that the owner moved. It never
/// says how many days are left, or went by without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InBloom {
    /// There is only room for them: for as many as this, which is the target.
    Room(u8),
    /// So many, for which there was room.
    Open(u8),
    /// The hill is as full as the owner wanted this week, with so many.
    Target(u8),
    /// More than the target, which is this.
    More(u8),
}

impl Screen {
    /// The flowers of this week, whichever day opened them. `None` if there is nothing to say, not
    /// even that there is room for some.
    pub fn in_bloom(&self) -> Option<InBloom> {
        let target = self.settings.movement_target();
        // A week has seven days.
        let moved = self.days_moved.min(7) as u8;
        if moved == 0 && self.is_on_vacation() {
            return None;
        }
        Some(match moved.cmp(&target) {
            _ if moved == 0 => InBloom::Room(target),
            Ordering::Less => InBloom::Open(moved),
            Ordering::Equal => InBloom::Target(moved),
            Ordering::Greater => InBloom::More(target),
        })
    }

    /// The newest flower, if today's check-in opened it.
    pub fn opened_today(&self) -> Option<InBloom> {
        self.in_bloom().filter(|_| self.checked_in)
    }
}
