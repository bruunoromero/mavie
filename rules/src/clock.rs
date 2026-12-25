//! The time of day and the day, as the phone's clock has them.

use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{Date, DateTime, Time, time},
};
use std::time::Duration;

const DAY_ENDS_AT_HOUR: i64 = 4;

/// No push is sent from midnight until then, except one the owner asks for.
pub(crate) const SILENT_UNTIL: Time = time(10, 30, 0, 0);

/// The day the owner is living, which ends at 04:00 local time instead of midnight.
pub fn day_of(now: &Zoned) -> Date {
    day_at(now.datetime())
}

pub(crate) fn day_at(local_time: DateTime) -> Date {
    local_time.saturating_sub(DAY_ENDS_AT_HOUR.hours()).date()
}

/// That time of a day by the phone's clock. `None` only at the end of the calendar.
pub(crate) fn timestamp(day: Date, at: Time, now: &Zoned) -> Option<Timestamp> {
    let at = day.to_datetime(at).to_zoned(now.time_zone().clone());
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

pub(crate) fn is_silent(now: &Zoned) -> bool {
    now.time() < SILENT_UNTIL
}

/// The time left until midnight, when the silent hours start.
pub(crate) fn until_silence(now: &Zoned) -> Duration {
    let midnight = now.tomorrow().and_then(|tomorrow| tomorrow.start_of_day());
    midnight
        .ok()
        .and_then(|midnight| midnight.duration_since(now).try_into().ok())
        .unwrap_or_default()
}
