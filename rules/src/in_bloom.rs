//! What the flowers of this week say in words. The hill itself shows them.

use crate::Screen;

/// How many flowers are in bloom, one for each day of this week that the owner moved. It never
/// says how many days are left, or went by without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InBloom {
    /// There is only room for them.
    None,
    First,
    Second,
    /// The hill is as full as the owner wanted this week.
    Third,
    More,
}

impl Screen {
    /// The flowers of this week, whichever day opened them.
    pub fn in_bloom(&self) -> InBloom {
        match self.days_moved {
            0 => InBloom::None,
            1 => InBloom::First,
            2 => InBloom::Second,
            3 => InBloom::Third,
            _ => InBloom::More,
        }
    }

    /// The newest flower, if today's check-in opened it. `None` also if the backend is too old
    /// to know of flowers.
    pub fn opened_today(&self) -> Option<InBloom> {
        let is_open = self.checked_in && self.days_moved > 0;
        is_open.then(|| self.in_bloom())
    }
}
