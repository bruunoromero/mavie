use jiff::{
    Timestamp, Zoned,
    tz::{Offset, TimeZone},
};
use leptos::{ev, prelude::*};
use mavie_rules::next_moment;
use std::time::Duration;

/// The phone's time. The zone is only today's offset, which is enough to know the day
/// without bringing every time zone's rules into the app.
pub fn now() -> Zoned {
    let now = js_sys::Date::new_0();
    let minutes_behind_utc = now.get_timezone_offset() as i32;
    let offset = Offset::from_seconds(-60 * minutes_behind_utc).unwrap_or(Offset::UTC);
    Timestamp::from_millisecond(now.get_time() as i64)
        .unwrap_or_default()
        .to_zoned(TimeZone::fixed(offset))
}

/// The time, which changes only when what the app shows may have to change with it. Call it
/// once: it keeps watching for as long as the page lives.
pub fn watch_clock() -> ReadSignal<Zoned> {
    let (time, set_time) = signal(now());
    let timer = StoredValue::new(None::<TimeoutHandle>);
    look(set_time, timer);
    // The phone slept through the timer, or is in another time zone by now.
    _ = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
            look(set_time, timer);
        }
    });
    time
}

/// Takes the time of this moment, and looks again at the next one that matters.
fn look(time: WriteSignal<Zoned>, timer: StoredValue<Option<TimeoutHandle>>) {
    let now = now();
    let wait = next_moment(&now).duration_since(now.timestamp());
    let wait = Duration::try_from(wait).unwrap_or_default();
    time.set(now);

    let next = set_timeout_with_handle(move || look(time, timer), wait).ok();
    if let Some(previous) = timer.try_update_value(|timer| std::mem::replace(timer, next)) {
        previous.inspect(TimeoutHandle::clear);
    }
}
