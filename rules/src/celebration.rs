//! How the app celebrates a check-in.

use crate::{Sky, chance::scramble, sky};
use jiff::Zoned;
use serde::{Deserialize, Serialize};

/// One way to celebrate. An app that doesn't know a name can't read the screen it is in, so
/// a new one can't simply be sent to every app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Celebration {
    Leaves,
    Dance,
    /// Only at night, when they can be seen.
    Fireflies,
    Birds,
    Somersault,
}

impl Celebration {
    const ALL: [Self; 5] = [
        Self::Leaves,
        Self::Dance,
        Self::Fireflies,
        Self::Birds,
        Self::Somersault,
    ];

    /// Draws one for a check-in made `now`, other than the `last`.
    pub(crate) fn draw(now: &Zoned, last: Option<Self>) -> Self {
        let is_night = sky(now) == Sky::Night;
        let fits = |drawn: &Self| Some(*drawn) != last && (is_night || *drawn != Self::Fireflies);
        let choice: Vec<_> = Self::ALL.into_iter().filter(fits).collect();
        let drawn = scramble(now.timestamp().as_millisecond() as u64) % choice.len() as u64;
        choice[drawn as usize]
    }
}
