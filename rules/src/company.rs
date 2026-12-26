//! Company: something to enjoy along the way, which Mavie names in one line. There is nothing to
//! answer, and nothing is stored for it.

use crate::{MovementPlace::Treadmill, MovementPlaces, Screen, Situation};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// None is an exercise, or anything that Mavie would have to prepare. An app that doesn't know a
/// name can't read the screen it is in, so a new one needs a new field of the [`Screen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Company {
    CheerfulMusic,
    Podcast,
    OldMusic,
    /// Only on the treadmill.
    Episode,
    Audiobook,
    FunnyPodcast,
}

impl Company {
    /// In the order in which they take turns, so that no two of a kind follow each other. Those
    /// that fit must never be seven or fourteen: each would then keep its weekday.
    const ALL: [Self; 6] = [
        Self::CheerfulMusic,
        Self::Podcast,
        Self::OldMusic,
        Self::Episode,
        Self::Audiobook,
        Self::FunnyPodcast,
    ];

    fn fits(self, places: MovementPlaces) -> bool {
        self != Self::Episode || places.has(Treadmill)
    }

    /// The one whose turn it is on that day. All that fit take turns by the calendar, also on days
    /// without a way to go.
    pub(crate) fn of_day(day: Date, places: MovementPlaces) -> Option<Self> {
        let mut fitting = Self::ALL.to_vec();
        fitting.retain(|it| it.fits(places));
        let days = (day - Date::ZERO).get_days();
        let turn = usize::try_from(days).ok()?.checked_rem(fitting.len())?;
        fitting.get(turn).copied()
    }
}

impl Screen {
    /// What to name on the way. `None` at any other step, and if the backend is older than this.
    pub fn company(&self, now: &Zoned) -> Option<Company> {
        self.company
            .filter(|_| self.situation(now) == Situation::OnTheWay)
    }
}
