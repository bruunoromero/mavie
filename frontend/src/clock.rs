use jiff::{
    Timestamp, Zoned,
    tz::{Offset, TimeZone},
};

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
