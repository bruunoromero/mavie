//! What Mavie points out on the home, once, right after the welcome. It isn't part of that, so that
//! whoever leaves in the middle still gets pushes.

use crate::{Screen, day_of};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// Whoever has a state from before there was one doesn't get it, which is why that is the default.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Tour {
    ToCome,
    /// Since that day, if it is known.
    Over(Option<Date>),
}

impl Default for Tour {
    fn default() -> Self {
        Self::Over(None)
    }
}

impl Tour {
    pub(crate) fn is_to_come(self) -> bool {
        matches!(self, Self::ToCome)
    }

    pub(crate) fn end(&mut self, now: &Zoned) {
        if self.is_to_come() {
            *self = Self::Over(Some(day_of(now)));
        }
    }

    /// Whether it just told the owner about the Workout Plan, or still will.
    pub(crate) fn speaks_of_plan(self, today: Date) -> bool {
        match self {
            Self::ToCome => true,
            Self::Over(day) => day == Some(today),
        }
    }
}

impl Screen {
    /// Whether Mavie shows the owner around now. In a Vacation there are no flowers to show, and a
    /// Workout is elsewhere, so it waits for the end of either.
    pub fn is_tour_due(&self) -> bool {
        self.has_tour && self.welcome.is_none() && !self.is_on_vacation() && self.workout.is_none()
    }
}
