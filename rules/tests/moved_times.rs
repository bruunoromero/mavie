//! A time that the owner changes holds for what is still to come. Nothing comes at once because of
//! it, and nothing twice.

use crate::common;

use common::{Mavie, clock, is_about_water, move_to};
use mavie_rules::{
    Action::{Later, Set},
    Event::{AlarmFired, AppOpened},
    Message,
    Setting::{FirstNudge, MealsAt, SilentFrom, WaterTime},
    WaterTime::Midday,
};

const FRIDAY: &str = "2026-12-25";

/// Mavie on a Friday at 13:00, after all alarms before `at`.
fn lunch_until(at: &str) -> Mavie {
    let mut mavie = Mavie::new();
    let picked = mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    let before = mavie.now(&format!("{FRIDAY} {at}")) - jiff::ToSpan::second(1);
    let before = before.strftime("%Y-%m-%d %H:%M:%S").to_string();
    mavie.alarms_until(&before, picked.next_wake);
    mavie
}

#[test]
fn a_late_alarm_brings_no_meal_question_that_later_silence_makes_due() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 20:01", Set(SilentFrom(clock("22:30"))));
    // The alarm for 22:00 is still to come.
    mavie.owner("2026-12-24 22:40", Set(SilentFrom(clock("23:30"))));
    let late = mavie.event("2026-12-24 22:41", AlarmFired);
    assert!(late.pushes.is_empty());
}

#[test]
fn a_later_first_nudge_does_not_bring_it_again() {
    let mut mavie = lunch_until("12:46");
    let set = mavie.owner("2026-12-25 12:46", Set(FirstNudge(10)));
    let nudges = mavie.nudges_of(FRIDAY, set);
    let times: Vec<_> = nudges.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(times, ["12:55", "13:05", "13:15"]);
}

#[test]
fn silence_put_back_brings_back_the_meal_question_that_waited() {
    for silent_from in ["22:11", "22:20"] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:01", move_to("2026-12-25", "19:00"));
        mavie.event("2026-12-25 21:40", AppOpened);
        // Its alarm at 22:00 is late, and the Later ends at 22:40.
        mavie.owner("2026-12-25 22:10", Later);
        let set = mavie.owner("2026-12-25 22:12", Set(SilentFrom(clock(silent_from))));
        assert!(set.pushes.is_empty());
        let silence = mavie.screen("2026-12-25 22:12").settings.silence;
        assert_eq!(silence.from, clock(silent_from));

        let back = mavie.owner("2026-12-25 22:14", Set(SilentFrom(clock("00:00"))));

        assert!(back.pushes.is_empty());
        let sent = mavie.alarms_until("2026-12-25 23:59", back.next_wake);
        let meals = sent.iter().filter(|(_, it)| it.message == Message::Meals);
        assert_eq!(meals.count(), 1, "silent from {silent_from}");
    }
}

#[test]
fn a_time_for_meals_put_back_waits_for_movement_as_before() {
    let mut mavie = Mavie::new();
    let moved = mavie.owner("2026-12-25 09:00", move_to(FRIDAY, "22:15"));
    // The last Nudge goes out at 22:30, so the question waits until 23:00.
    mavie.alarms_until("2026-12-25 22:30", moved.next_wake);
    mavie.owner("2026-12-25 22:31", Set(MealsAt(clock("23:30"))));
    let back = mavie.owner("2026-12-25 22:32", Set(MealsAt(clock("22:00"))));
    let sent = mavie.alarms_until("2026-12-26 01:00", back.next_wake);
    let times: Vec<_> = sent.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(times, ["2026-12-25 23:00"]);
}

#[test]
fn water_and_meals_come_once_whatever_is_moved() {
    let at = |at| {
        let which = Midday;
        let at = clock(at);
        Set(WaterTime { which, at })
    };
    // A free day.
    let mut mavie = Mavie::new();
    let set = mavie.owner("2026-12-24 12:00", at("11:30"));
    assert!(set.pushes.is_empty());
    let sent = mavie.alarms_until("2026-12-24 13:30", set.next_wake);
    assert!(sent.is_empty());

    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 12:00", AlarmFired);
    assert_eq!(mavie.event("2026-12-24 13:00", AlarmFired).pushes.len(), 1);
    let set = mavie.owner("2026-12-24 13:10", at("14:00"));
    let sent = mavie.alarms_until("2026-12-24 16:00", set.next_wake);
    assert!(!sent.iter().any(|(_, push)| is_about_water(push)));

    let meals = |mavie: &mut Mavie, at: &str, to| {
        let set = mavie.owner(&format!("2026-12-24 {at}"), Set(MealsAt(clock(to))));
        assert!(set.pushes.is_empty());
        let sent = mavie.alarms_until("2026-12-24 23:59", set.next_wake);
        let meals = sent
            .into_iter()
            .filter(|(_, it)| it.message == Message::Meals);
        meals.map(|(at, _)| at[11..].to_owned()).collect::<Vec<_>>()
    };
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 21:30", AlarmFired);
    assert_eq!(meals(&mut mavie.clone(), "21:40", "22:30"), ["22:30"]);
    mavie.event("2026-12-24 22:00", AlarmFired);
    assert!(meals(&mut mavie, "22:10", "22:30").is_empty());
}

#[test]
fn a_running_later_still_ends_as_promised_after_a_change_of_the_first_nudge() {
    let mut mavie = lunch_until("12:12");
    // It ends before the first Nudge, and then after it.
    mavie.owner("2026-12-25 12:12", Later);
    let set = mavie.owner("2026-12-25 12:13", Set(FirstNudge(20)));
    let nudges = mavie.nudges_of(FRIDAY, set);
    let times: Vec<_> = nudges.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(times, ["12:42", "12:52", "13:02", "13:12"]);
}
