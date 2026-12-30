//! The time of day and the day, as the phone's clock has them.

use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{Date, DateTime, Time, time},
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const DAY_ENDS_AT: Time = time(4, 0, 0, 0);
pub(crate) const MINUTES_OF_DAY: i64 = 24 * 60;

/// The hours of each day in which nothing is sent, except what the owner asks for. They contain
/// the end of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Silence {
    pub from: Time,
    pub until: Time,
}

impl Default for Silence {
    fn default() -> Self {
        Self {
            from: Time::midnight(),
            until: time(10, 30, 0, 0),
        }
    }
}

impl Silence {
    /// When they end and begin again, in minutes from the start of the owner's day.
    pub(crate) fn around_day(self) -> (i64, i64) {
        let from = match minutes_into_day(self.from) {
            0 => MINUTES_OF_DAY,
            from => from,
        };
        (minutes_into_day(self.until), from)
    }

    pub(crate) fn is_at(self, now: &Zoned) -> bool {
        let (until, from) = self.around_day();
        let minutes = minutes_into_day(now.time());
        // When the clocks go back, a time from before they began comes again.
        let have_begun = minutes >= from || self.begins_in(now).is_zero();
        minutes < until || have_begun
    }

    /// When they begin on `day`, which can be after midnight.
    pub(crate) fn begins(self, day: Date, now: &Zoned) -> Option<Timestamp> {
        let day = if self.from == DAY_ENDS_AT {
            day.tomorrow().ok()?
        } else {
            day
        };
        timestamp(day, self.from, now)
    }

    /// The time left until they begin.
    pub(crate) fn begins_in(self, now: &Zoned) -> Duration {
        self.begins(day_of(now), now)
            .and_then(|begins| begins.duration_since(now.timestamp()).try_into().ok())
            .unwrap_or_default()
    }
}

/// When the day that the owner is living ends.
pub(crate) fn end_of_day(now: &Zoned) -> Timestamp {
    next_of(now, [DAY_ENDS_AT])
}

/// The day the owner is living, which ends at 04:00 local time instead of midnight.
pub fn day_of(now: &Zoned) -> Date {
    day_at(now.datetime())
}

pub(crate) fn day_at(local_time: DateTime) -> Date {
    let hours = i64::from(DAY_ENDS_AT.hour()).hours();
    local_time.saturating_sub(hours).date()
}

pub(crate) fn minutes_into_day(at: Time) -> i64 {
    let minutes = |at: Time| i64::from(at.hour()) * 60 + i64::from(at.minute());
    (minutes(at) - minutes(DAY_ENDS_AT)).rem_euclid(MINUTES_OF_DAY)
}

/// That time of the owner's `day`, which goes on after midnight.
pub(crate) fn on_day(day: Date, at: Time) -> DateTime {
    let is_after_midnight = at < DAY_ENDS_AT;
    let date = day.saturating_add(i64::from(is_after_midnight).days());
    date.to_datetime(at)
}

/// The same by the phone's clock. `None` only at the end of the calendar.
pub(crate) fn timestamp(day: Date, at: Time, now: &Zoned) -> Option<Timestamp> {
    let at = on_day(day, at).to_zoned(now.time_zone().clone());
    Some(at.ok()?.timestamp())
}

/// When the next of these times of day comes. There must be one at least.
pub(crate) fn next_of(
    now: &Zoned,
    times: impl IntoIterator<Item = Time, IntoIter: Clone>,
) -> Timestamp {
    let moments = times.into_iter();
    let later_today = moments.clone().filter(|at| *at > now.time()).min();
    let next = match later_today {
        Some(at) => now.with().time(at).build(),
        None => now.tomorrow().and_then(|tomorrow| {
            let first = moments.min().unwrap_or(Time::midnight());
            tomorrow.with().time(first).build()
        }),
    };
    // Fails only at the end of the calendar.
    next.map_or(Timestamp::MAX, |next| next.timestamp())
}
