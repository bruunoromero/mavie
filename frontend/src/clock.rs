use jiff::{
    Timestamp, Zoned,
    civil::Time,
    tz::{Offset, TimeZone},
};
use leptos::{ev, prelude::*};
use mavie_rules::{Screen, next_moment};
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

/// A time as the owner reads it.
pub fn clock_time(time: Time) -> String {
    time.strftime("%H:%M").to_string()
}

/// The time, which changes only when what the app shows may have to change with it. That also
/// depends on the `screen`, if there is one. Call it once: it keeps watching for as long as the
/// page lives.
pub fn watch_clock(screen: RwSignal<Option<Screen>>) -> ReadSignal<Zoned> {
    let (time, set_time) = signal(now());
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let look = move || look(set_time, timer, screen);
    Effect::new(move |_| {
        screen.track();
        look();
    });
    // The phone slept through the timer, or is in another time zone by now.
    _ = window_event_listener(ev::visibilitychange, move |_| {
        if !document().hidden() {
            look();
        }
    });
    time
}

/// Takes the time of this moment, and looks again at the next one that matters.
fn look(
    time: WriteSignal<Zoned>,
    timer: StoredValue<Option<TimeoutHandle>>,
    screen: RwSignal<Option<Screen>>,
) {
    let now = now();
    // The backend needn't be in reach for that. Once it is shown, this looks again.
    let over = screen.with_untracked(|screen| screen.as_ref()?.after_forgotten(&now));
    if over.is_some() {
        screen.set(over);
    }
    let next = screen.with_untracked(|screen| match screen {
        Some(screen) => screen.next_moment(&now),
        None => next_moment(&now),
    });
    let wait = next.duration_since(now.timestamp());
    let wait = Duration::try_from(wait).unwrap_or_default();
    time.set(now);

    let next = set_timeout_with_handle(move || look(time, timer, screen), wait).ok();
    if let Some(previous) = timer.try_update_value(|timer| std::mem::replace(timer, next)) {
        previous.inspect(TimeoutHandle::clear);
    }
}
