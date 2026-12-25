//! A time that the owner changes holds for what is still to come. Nothing comes at once because of
//! it, and nothing twice, unless the whole slot is ahead again.

mod common;

use common::{Mavie, clock, is_about_water, move_slot, pick};
use mavie_rules::{
    Action::{InMeeting, Set},
    Event::AlarmFired,
    Message,
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Setting::{FirstNudge, MealsAt, SilentUntil, WaterTime},
    Situation::{GetUp, InMeeting as Meeting, Planned},
    WaterTime::Midday,
};

const FRIDAY: &str = "2026-12-25";

/// Mavie on a Friday with lunch as its slot, after all alarms before `at`.
fn lunch_until(at: &str) -> Mavie {
    let mut mavie = Mavie::new();
    let picked = mavie.owner("2026-12-25 09:00", pick(Lunch));
    let before = mavie.now(&format!("{FRIDAY} {at}")) - jiff::ToSpan::second(1);
    let before = before.strftime("%Y-%m-%d %H:%M:%S").to_string();
    mavie.alarms_until(&before, picked.next_wake);
    mavie
}

/// The nudges for Movement that follow when the owner moves lunch from 13:00, at a time that day.
fn after_moving(mavie: &mut Mavie, at: &str, to: &str) -> Vec<String> {
    let moved = mavie.owner(&format!("{FRIDAY} {at}"), move_slot(Lunch, to));
    let nudges = mavie.nudges_of(FRIDAY, moved).into_iter();
    nudges.map(|(at, _)| at).collect()
}

#[test]
fn a_slot_whose_series_is_ahead_again_gets_all_of_it() {
    for at in ["12:00", "12:50", "13:30"] {
        let mut mavie = lunch_until(at);
        let nudges = after_moving(&mut mavie.clone(), at, "15:00");
        assert_eq!(nudges, ["14:45", "14:55", "15:05", "15:15"], "at {at}");

        mavie.owner(&format!("{FRIDAY} {at}"), move_slot(Lunch, "15:00"));
        let now = format!("{FRIDAY} {at}");
        assert_eq!(mavie.situation(&now), Planned(Lunch));
    }
}

#[test]
fn otherwise_nothing_that_went_out_comes_twice() {
    // The first two came at 12:45 and 12:55.
    let mut mavie = lunch_until("13:00");
    let nudges = after_moving(&mut mavie, "13:00", "13:10");
    assert_eq!(nudges, ["13:15", "13:25"]);
    assert_eq!(mavie.situation("2026-12-25 13:01"), GetUp(Lunch));
}

#[test]
fn what_a_new_time_puts_into_the_past_never_comes() {
    let mut mavie = lunch_until("12:10");
    // It would have begun at 11:55.
    assert_eq!(
        after_moving(&mut mavie, "12:10", "12:10"),
        ["12:15", "12:25"]
    );

    let mut mavie = lunch_until("12:40");
    assert!(after_moving(&mut mavie, "12:40", "12:00").is_empty());
}

#[test]
fn a_running_meeting_still_ends_as_promised_and_the_moved_slot_follows() {
    let mut mavie = lunch_until("12:50");
    mavie.owner("2026-12-25 12:50", InMeeting);

    let nudges = after_moving(&mut mavie, "12:51", "15:00");

    assert_eq!(nudges, ["13:20", "14:45", "14:55", "15:05", "15:15"]);
    assert_eq!(mavie.situation("2026-12-25 13:00"), Meeting);
}

#[test]
fn a_slot_moved_into_a_running_meeting_waits_for_its_end() {
    let mut mavie = lunch_until("11:55");
    mavie.owner("2026-12-25 11:55", InMeeting);

    // It is over at 12:25, and the first one would come at 12:15.
    let nudges = after_moving(&mut mavie, "11:56", "12:30");

    assert_eq!(nudges, ["12:25", "12:35", "12:45", "12:55"]);
}

#[test]
fn a_meeting_that_is_over_no_longer_matters_for_a_moved_slot() {
    let mut mavie = lunch_until("12:50");
    let told = mavie.owner("2026-12-25 12:50", InMeeting);
    mavie.alarms_until("2026-12-25 13:21", told.next_wake);

    let nudges = after_moving(&mut mavie, "13:25", "15:00");

    assert_eq!(nudges, ["14:45", "14:55", "15:05", "15:15"]);
    assert_eq!(mavie.situation("2026-12-25 13:26"), Planned(Lunch));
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
fn moving_another_slot_changes_nothing_today() {
    let mut mavie = lunch_until("13:00");
    let moved = mavie.owner("2026-12-25 13:00", move_slot(AfterWork, "18:00"));
    let nudges = mavie.nudges_of(FRIDAY, moved);
    let times: Vec<_> = nudges.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(times, ["13:05", "13:15"]);
}

#[test]
fn a_day_without_an_answer_goes_by_the_moved_slot_too() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", pick(BeforeWork));
    let moved = mavie.owner("2026-12-25 09:00", move_slot(BeforeWork, "11:30"));

    let nudges = mavie.nudges_of(FRIDAY, moved);

    assert_eq!(nudges[0].0, "11:15");
    assert_eq!(nudges[0].1, Message::NudgeFirst);
    assert_eq!(nudges.len(), 4);
}

#[test]
fn the_question_that_came_does_not_come_again() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 20:00", AlarmFired);
    let asked = mavie.event("2026-12-25 10:30", AlarmFired).pushes;
    assert_eq!(asked[0].message, Message::Question);

    let set = mavie.owner("2026-12-25 10:31", Set(SilentUntil(clock("10:45"))));
    assert!(set.pushes.is_empty());
    let sent = mavie.alarms_until("2026-12-25 23:59", set.next_wake);
    assert!(sent.iter().all(|(_, it)| it.message != Message::Question));

    // Set before it came, but to a time that is over: not at once.
    let mut mavie = Mavie::new();
    let set = mavie.owner("2026-12-25 09:30", Set(SilentUntil(clock("09:00"))));
    assert!(set.pushes.is_empty());
    let sent = mavie.alarms_until("2026-12-25 12:00", set.next_wake);
    assert!(sent.is_empty());
}

#[test]
fn water_and_meals_come_once_whatever_is_moved() {
    let at = |at| {
        let which = Midday;
        let at = clock(at);
        Set(WaterTime { which, at })
    };
    // An Office Day.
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
