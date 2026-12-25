//! The one thing that matters now, which is what the home shows.

use crate::{DayKind, Mood, Screen, mood, sky};
use jiff::Zoned;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situation {
    /// The owner checked in today, which comes before everything else.
    Started,
    /// Mavie sleeps, whatever the day was. A check-in is still possible.
    Night,
    /// Nothing is asked today, but the owner can still move.
    OfficeDay,
    /// Movement is up next.
    HomeDay,
    /// The same, but the backend is older than Home Days, so no day can be flipped.
    Unplanned,
}

impl Screen {
    /// Works for as long as the screen is about today, so the app can move on to the next
    /// situation without a connection.
    pub fn situation(&self, now: &Zoned) -> Situation {
        match mood(sky(now), self.checked_in) {
            Mood::Happy => Situation::Started,
            Mood::Asleep => Situation::Night,
            Mood::Ready => match self.days.iter().find(|it| it.day == self.day) {
                Some(today) if today.kind == DayKind::Office => Situation::OfficeDay,
                Some(_) => Situation::HomeDay,
                None => Situation::Unplanned,
            },
        }
    }
}
