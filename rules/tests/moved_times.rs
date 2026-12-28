//! A time that the owner changes holds for what is still to come. Nothing comes at once because of
//! it, and nothing twice, unless the whole slot is ahead again.

use crate::common;

use common::{Mavie, clock, is_about_water, move_slot, pick};
use mavie_rules::{
    Action::{CheckIn, Later, Set, UndoCheckIn},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    Message,
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Setting::{FirstNudge, MealsAt, SilentFrom, SilentUntil, WaterTime},
    Situation::{self, GetUp, Planned},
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
fn a_running_later_still_ends_as_promised_and_the_moved_slot_follows() {
    let mut mavie = lunch_until("12:50");
    mavie.owner("2026-12-25 12:50", Later);

    let nudges = after_moving(&mut mavie, "12:51", "15:00");

    assert_eq!(nudges, ["13:20", "14:45", "14:55", "15:05", "15:15"]);
    assert_eq!(mavie.situation("2026-12-25 13:00"), Situation::Later);
}

#[test]
fn a_slot_moved_into_a_running_later_waits_for_its_end() {
    let mut mavie = lunch_until("11:55");
    mavie.owner("2026-12-25 11:55", Later);

    // It is over at 12:25, and the first one would come at 12:15.
    let nudges = after_moving(&mut mavie, "11:56", "12:30");

    assert_eq!(nudges, ["12:25", "12:35", "12:45", "12:55"]);
}

#[test]
fn a_later_that_is_over_no_longer_matters_for_a_moved_slot() {
    let mut mavie = lunch_until("12:50");
    let told = mavie.owner("2026-12-25 12:50", Later);
    mavie.alarms_until("2026-12-25 13:21", told.next_wake);

    let nudges = after_moving(&mut mavie, "13:25", "15:00");

    assert_eq!(nudges, ["14:45", "14:55", "15:05", "15:15"]);
    assert_eq!(mavie.situation("2026-12-25 13:26"), Planned(Lunch));
}

/// All that comes about Movement from `at` on, whatever was set before, if the owner moves lunch to
/// these times one after the other.
fn after_all(mavie: &Mavie, at: &str, times: &[&str]) -> Vec<(String, Message)> {
    let mut mavie = mavie.clone();
    let mut last = mavie.event(&format!("{FRIDAY} {at}"), AppOpened);
    for to in times {
        last = mavie.owner(&format!("{FRIDAY} {at}"), move_slot(Lunch, to));
    }
    mavie.nudges_of(FRIDAY, last)
}

#[test]
fn a_slot_moved_away_and_back_repeats_and_loses_nothing() {
    // Before, between and after its nudges.
    for at in ["12:30", "12:50", "13:00", "13:10", "13:20"] {
        let mavie = lunch_until(at);
        for back in ["13:00", "13:10"] {
            let straight = after_all(&mavie, at, &[back]);
            for detour in [&["15:00", back][..], &["15:00", "16:00", back]] {
                assert_eq!(
                    after_all(&mavie, at, detour),
                    straight,
                    "at {at}: {detour:?}"
                );
            }
        }
    }
}

#[test]
fn a_later_keeps_its_place_when_a_slot_is_moved_away_and_back() {
    // One before the first nudge, one between two, and one that ends too early for the slot. Each
    // while it lasts and after its end.
    for (told, at) in [
        ("12:40", "12:45"),
        ("12:40", "13:15"),
        ("12:50", "12:55"),
        ("12:50", "13:25"),
        ("11:55", "12:00"),
        ("11:55", "12:30"),
    ] {
        let mut mavie = lunch_until(told);
        let later = mavie.owner(&format!("{FRIDAY} {told}"), Later);
        mavie.alarms_until(&format!("{FRIDAY} {at}"), later.next_wake);
        let untouched = after_all(&mavie, at, &[]);
        assert!(!untouched.is_empty());
        // 14:30 moves the slot out of the Later, and 12:35 into the early one.
        for detour in [&["14:30", "13:00"][..], &["12:35", "14:30", "13:00"]] {
            let nudges = after_all(&mavie, at, detour);
            assert_eq!(nudges, untouched, "told at {told}, at {at}: {detour:?}");
        }
    }
}

#[test]
fn what_the_owner_says_in_between_holds_after_a_slot_is_moved_back() {
    let moved_away = |told: Option<&str>| {
        let mut mavie = lunch_until("12:50");
        if let Some(told) = told {
            mavie.owner(&format!("{FRIDAY} {told}"), Later);
        }
        mavie.owner("2026-12-25 12:52", move_slot(Lunch, "15:00"));
        mavie
    };
    // A new Later, which ends as Mavie said.
    let mut mavie = moved_away(None);
    mavie.owner("2026-12-25 12:53", Later);
    assert_eq!(
        after_moving(&mut mavie, "12:54", "13:00"),
        ["13:23", "13:33", "13:43"]
    );

    // The end of the old one.
    let mut mavie = moved_away(Some("12:50"));
    mavie.owner("2026-12-25 12:53", CheckIn(Movement));
    mavie.owner("2026-12-25 12:53", UndoCheckIn(Movement));
    after_moving(&mut mavie, "12:54", "13:00");
    assert_eq!(mavie.situation("2026-12-25 12:54"), GetUp(Lunch));

    // Another slot, which has nothing to do with it.
    let mut mavie = moved_away(Some("12:50"));
    mavie.owner("2026-12-25 12:53", pick(AfterWork));
    mavie.owner("2026-12-25 12:53", pick(Lunch));
    assert_eq!(
        after_moving(&mut mavie, "12:54", "13:00"),
        ["12:55", "13:05", "13:15"]
    );
}

#[test]
fn a_slot_moved_back_does_not_repeat_what_went_out_before_a_flight() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    let picked = mavie.owner("2026-12-25 09:00", pick(Lunch));
    let sent = mavie.alarms_until("2026-12-25 12:46", picked.next_wake);
    assert_eq!(sent.len(), 1);
    mavie.travel_to(common::SAO_PAULO);
    let untouched = after_all(&mavie, "09:00", &[]);
    assert_eq!(after_all(&mavie, "09:00", &["15:00", "13:00"]), untouched);
}

#[test]
fn a_slot_put_back_from_a_time_that_is_over_repeats_nothing() {
    // The series can be ahead again although some of it went out: after a flight, here with a
    // Later since then, and after a later first nudge.
    let mut flown = Mavie::new();
    flown.travel_to("Asia/Tokyo");
    let picked = flown.owner("2026-12-25 09:00", pick(Lunch));
    let sent = flown.alarms_until("2026-12-25 13:16", picked.next_wake);
    assert_eq!(sent.len(), 4);
    flown.travel_to(common::SAO_PAULO);
    let told = flown.owner("2026-12-25 11:40", Later);
    let sent = flown.alarms_until("2026-12-25 12:10", told.next_wake);
    assert_eq!(sent.len(), 1);

    let mut closer = lunch_until("12:46");
    closer.owner("2026-12-25 12:46", Set(FirstNudge(10)));

    for (mavie, at, left) in [(flown, "12:11", 0), (closer, "12:46", 3)] {
        let untouched = after_all(&mavie, at, &[]);
        assert_eq!(untouched.len(), left, "at {at}");
        for detour in [
            &["12:00", "13:00"][..],
            &["12:00", "15:00", "13:00"],
            &["15:00", "12:00", "13:00"],
        ] {
            let nudges = after_all(&mavie, at, detour);
            assert_eq!(nudges, untouched, "at {at}: {detour:?}");
        }
    }
}

#[test]
fn a_slot_put_back_after_an_early_later_keeps_its_series() {
    let mut mavie = lunch_until("11:55");
    mavie.owner("2026-12-25 11:55", Later);
    // Lunch at 12:10 has only its last nudge left, and its alarm at 12:25 is late.
    mavie.owner("2026-12-25 12:24", move_slot(Lunch, "12:10"));
    let nudges = after_moving(&mut mavie, "12:26", "13:00");
    assert_eq!(nudges, ["12:45", "12:55", "13:05", "13:15"]);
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
fn a_nudge_at_the_new_time_makes_the_move_final() {
    let mut mavie = lunch_until("13:20");
    let moved = mavie.owner("2026-12-25 13:20", move_slot(Lunch, "15:00"));
    let sent = mavie.alarms_until("2026-12-25 14:50", moved.next_wake);
    assert_eq!(sent.len(), 1);
    // Only the first of the new series is over, and not all as at 13:00.
    let nudges = after_moving(&mut mavie, "14:50", "15:02");
    assert_eq!(nudges, ["14:57", "15:07", "15:17"]);
}

#[test]
fn a_late_alarm_brings_nothing_that_was_not_due_before_the_slot_moved() {
    let mut mavie = lunch_until("12:45");
    // Its alarm for 12:45 is still to come.
    let moved = mavie.owner("2026-12-25 12:46", move_slot(Lunch, "12:20"));
    assert!(moved.pushes.is_empty());
    let late = mavie.event("2026-12-25 12:46:30", AlarmFired);
    assert!(late.pushes.is_empty(), "{:?}", late.pushes);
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
    mavie.owner("2026-12-24 20:00", move_slot(BeforeWork, "11:30"));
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
fn silence_put_back_brings_back_the_meal_question_that_waited() {
    for silent_from in ["22:11", "22:20"] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:01", pick(AfterWork));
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
