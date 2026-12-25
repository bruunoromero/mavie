//! What the owner said about the last days, for a [`State`](crate::State) that keeps no history.

use crate::day_of;
use jiff::{ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One value for today, and that of the day before, which travelling can bring back.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct ByDay<T>(BTreeMap<Date, T>);

impl<T> Default for ByDay<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<T: Copy> ByDay<T> {
    /// Changes nothing if `day` isn't today, so that a late request can't change another.
    pub(crate) fn set(&mut self, day: Date, value: T, now: &Zoned) {
        if day != day_of(now) {
            return;
        }
        self.0.insert(day, value);
        self.0.retain(|it, _| *it >= day.saturating_sub(1.day()));
    }

    pub(crate) fn on(&self, day: Date) -> Option<T> {
        self.0.get(&day).copied()
    }
}
