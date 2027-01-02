//! Water is nudged about at 13:00, 17:00 and 21:00, but only while the owner is behind: with no
//! bottle by 13:00 or 17:00, or fewer than two by 21:00. Movement always comes first.

use crate::common;

use common::{Mavie, is_about_water, move_to, sent_on};
use mavie_rules::{
    Action::{self, AddBottle, CheckIn},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    Message::{self, WaterAfternoon, WaterEvening, WaterMidday},
    Outcome, Page, Push,
};
use std::time::Duration;

// The 24th of December 2026 is a Thursday and a free day, the 25th a Friday and a Movement Day.

const THURSDAY: &str = "2026-12-24";
const FRIDAY: &str = "2026-12-25";

/// When water is nudged about on a day on which each of these happens.
fn times(day: &str, steps: &[(&str, Action)]) -> Vec<String> {
    let sent = sent_on(day, steps).into_iter();
    let water = sent.filter(|(_, push)| is_about_water(push));
    water.map(|(at, _)| at).collect()
}

fn bottles(day: &str, makes: u8) -> Action {
    let day = day.parse().unwrap();
    AddBottle { day, makes }
}

fn about_water(pushes: &[Push]) -> Vec<Message> {
    let water = pushes.iter().filter(|push| is_about_water(push));
    water.map(|push| push.message).collect()
}

#[test]
fn it_comes_at_most_three_times_on_movement_days_and_free_days() {
    for day in [THURSDAY, FRIDAY] {
        assert_eq!(times(day, &[]), ["13:00", "17:00", "21:00"]);
    }
}

#[test]
fn a_bottle_by_13_00_or_17_00_is_enough_until_then_and_two_by_21_00() {
    let one_at = |at| times(FRIDAY, &[(at, bottles(FRIDAY, 1))]);
    assert_eq!(one_at("12:59"), ["21:00"]);
    assert_eq!(one_at("16:59"), ["13:00", "21:00"]);
    assert_eq!(one_at("20:59"), ["13:00", "17:00", "21:00"]);
}

#[test]
fn nothing_comes_once_the_target_is_met() {
    let both = |first, second| {
        let steps = [(first, bottles(FRIDAY, 1)), (second, bottles(FRIDAY, 2))];
        times(FRIDAY, &steps)
    };
    assert_eq!(both("09:30", "09:40"), Vec::<String>::new());
    assert_eq!(both("12:00", "20:59"), Vec::<String>::new());
    assert_eq!(both("13:01", "13:02"), ["13:00"]);
    let more = [("10:00", bottles(FRIDAY, 5))];
    assert_eq!(times(FRIDAY, &more), Vec::<String>::new());
}

#[test]
fn undoing_a_bottle_brings_back_only_those_still_to_come() {
    let steps = [
        ("12:00", bottles(FRIDAY, 1)),
        (
            "13:01",
            Action::UndoBottle {
                day: FRIDAY.parse().unwrap(),
                leaves: 0,
            },
        ),
    ];
    assert_eq!(times(FRIDAY, &steps), ["17:00", "21:00"]);
}

#[test]
fn each_one_of_a_day_says_something_else_and_leads_to_the_bottle() {
    let mut sent = sent_on(FRIDAY, &[]);
    sent.retain(|(_, push)| is_about_water(push));
    let messages: Vec<_> = sent.iter().map(|(_, push)| push.message).collect();
    assert_eq!(messages, [WaterMidday, WaterAfternoon, WaterEvening]);
    for (at, push) in &sent {
        assert_eq!(push.opens, Page::Home);
        assert_eq!(push.address(), "/?tapped");
        assert_eq!(push.useful_for, Duration::from_secs(60 * 60), "{at}");
    }
    let json = r#"{"message":"water_midday","opens":"home"}"#;
    assert_eq!(serde_json::to_string(&sent[0].1).unwrap(), json);
}

#[test]
fn they_come_after_not_today_too_which_is_only_about_movement() {
    let skipped = [("10:00", Action::Skip)];
    assert_eq!(times(FRIDAY, &skipped), ["13:00", "17:00", "21:00"]);
}

#[test]
fn they_stop_in_an_absence_which_a_bottle_puts_off() {
    let last_after = |mavie: &mut Mavie, last| {
        let mut sent = mavie.alarms_until("2027-02-20 23:59", last);
        sent.retain(|(_, push)| is_about_water(push));
        sent.pop().unwrap().0
    };
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 09:00", AppOpened).next_wake;
    let mut drank = mavie.clone();
    assert_eq!(last_after(&mut mavie, opened), "2027-01-06 21:00");

    let bottle = drank.owner("2026-12-30 09:00", bottles("2026-12-30", 2));
    assert_eq!(last_after(&mut drank, bottle.next_wake), "2027-01-12 21:00");
}

/// What the first alarm since 11:30 on Friday sends, if it only comes at that time.
fn late_alarm(at: &str, bottles_on_friday: u8) -> Outcome {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:30", bottles(FRIDAY, bottles_on_friday));
    mavie.event(at, AlarmFired)
}

#[test]
fn a_late_alarm_sends_only_the_newest_and_only_within_the_hour() {
    let sent = |at, bottles| about_water(&late_alarm(at, bottles).pushes);
    assert_eq!(sent("2026-12-25 13:59", 0), [WaterMidday]);
    assert_eq!(sent("2026-12-25 14:00", 0), []);
    assert_eq!(sent("2026-12-25 17:20", 0), [WaterAfternoon]);
    assert_eq!(sent("2026-12-25 18:00", 0), []);
    assert_eq!(sent("2026-12-25 21:20", 0), [WaterEvening]);
    assert_eq!(sent("2026-12-25 21:20", 1), [WaterEvening]);
    assert_eq!(sent("2026-12-25 23:20", 0), []);
    // Friday lasts until 04:00, but nothing goes out at night.
    assert_eq!(sent("2026-12-26 00:30", 0), []);
    assert_eq!(sent("2026-12-26 13:20", 0), [WaterMidday]);

    let late = late_alarm("2026-12-25 13:40", 0);
    assert_eq!(late.pushes[0].useful_for, Duration::from_secs(20 * 60));
}

#[test]
fn a_repeated_alarm_sends_nothing_again() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 12:00", AppOpened);
    assert_eq!(mavie.event("2026-12-24 13:00", AlarmFired).pushes.len(), 1);
    let again = mavie.event("2026-12-24 13:00", AlarmFired);
    assert!(again.pushes.is_empty());
    assert_eq!(mavie.local(again.next_wake), "2026-12-24 17:00");
}

#[test]
fn what_happens_between_its_time_and_the_alarm_counts() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 12:00", AppOpened);
    let opened = mavie.event("2026-12-24 13:00", AppOpened);
    assert!(opened.pushes.is_empty());
    assert_eq!(mavie.local(opened.next_wake), "2026-12-24 13:00");

    let mut drank = mavie.clone();
    drank.owner("2026-12-24 13:01", bottles(THURSDAY, 1));
    assert!(
        drank
            .event("2026-12-24 13:02", AlarmFired)
            .pushes
            .is_empty()
    );

    let alarm = mavie.event("2026-12-24 13:02", AlarmFired);
    assert_eq!(about_water(&alarm.pushes), [WaterMidday]);
}

#[test]
fn travelling_brings_each_at_most_once_a_day_by_the_phones_clock() {
    let water_until = |mavie: &mut Mavie, last: Outcome, until: &str| {
        let sent = mavie.alarms_until(until, last.next_wake).into_iter();
        let water = sent.filter(|(_, push)| is_about_water(push));
        water.map(|(at, _)| at).collect::<Vec<_>>()
    };
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 12:00", AppOpened);
    let sent = water_until(&mut mavie, opened, "2026-12-24 17:30");
    assert_eq!(sent, ["2026-12-24 13:00", "2026-12-24 17:00"]);
    // It is 13:30 there, and 17:00 comes again.
    mavie.travel_to("America/Denver");
    let landed = mavie.event("2026-12-24 13:30", AppOpened);
    let sent = water_until(&mut mavie, landed, "2026-12-24 23:59");
    assert_eq!(sent, ["2026-12-24 21:00"]);

    // Three hours ahead 17:00 is over by the time the owner lands.
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 15:00", AppOpened);
    mavie.travel_to("Europe/Lisbon");
    let landed = mavie.event("2026-12-24 18:10", AppOpened);
    let sent = water_until(&mut mavie, landed, "2026-12-24 23:59");
    assert_eq!(sent, ["2026-12-24 21:00"]);
}

#[test]
fn close_to_a_nudge_for_movement_it_is_dropped() {
    // Lunch calls four times from 12:45 to 13:15.
    let lunch = [("10:00", move_to("2026-12-25", "13:00"))];
    assert_eq!(times(FRIDAY, &lunch), ["17:00", "21:00"]);
    // One that went out counts also once the owner moved.
    let moved = [
        ("10:00", move_to("2026-12-25", "13:00")),
        ("12:46", CheckIn(Movement)),
    ];
    assert_eq!(times(FRIDAY, &moved), ["17:00", "21:00"]);
    // One that will not come doesn't.
    let moved = [
        ("10:00", move_to("2026-12-25", "13:00")),
        ("12:44", CheckIn(Movement)),
    ];
    assert_eq!(times(FRIDAY, &moved), ["13:00", "17:00", "21:00"]);
    // A Later makes both wait for its end, or moves Movement next to it.
    let after = |at| {
        times(
            FRIDAY,
            &[
                ("10:00", move_to("2026-12-25", "19:00")),
                (at, Action::Later),
            ],
        )
    };
    assert_eq!(after("16:50"), ["13:00", "21:00"]);
    assert_eq!(after("16:10"), ["13:00", "21:00"]);
    assert_eq!(after("16:00"), ["13:00", "17:00", "21:00"]);
}

#[test]
fn a_time_that_nobody_responds_to_stops_nothing_later() {
    // One that nobody responds to stays on the home for hours, and stops nothing.
    let ignored = [("10:00", move_to("2026-12-25", "11:00"))];
    assert_eq!(times(FRIDAY, &ignored), ["13:00", "17:00", "21:00"]);
}

#[test]
fn a_late_alarm_for_both_sends_only_the_one_for_movement() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:30", move_to("2026-12-25", "13:00"));
    let late = mavie.event("2026-12-25 13:25", AlarmFired);
    let messages: Vec<_> = late.pushes.iter().map(|push| push.message).collect();
    assert_eq!(messages, [Message::NudgeLast]);
    assert_eq!(mavie.local(late.next_wake), "2026-12-25 17:00");
}

#[test]
fn in_a_later_it_is_dropped_because_movement_comes_at_its_end() {
    for (told, left) in [
        ("12:50", ["17:00", "21:00"]),
        ("16:40", ["13:00", "21:00"]),
        ("20:50", ["13:00", "17:00"]),
    ] {
        assert_eq!(times(FRIDAY, &[(told, Action::Later)]), left, "{told}");
        // Also if it ends early: what was dropped stays away.
        let after = ["13:05", "17:01", "21:05"];
        let ended = after.into_iter().find(|at| *at > told).unwrap();
        let steps = [(told, Action::Later), (ended, CheckIn(Movement))];
        assert_eq!(times(FRIDAY, &steps), left, "{told}");
    }
    // It ends long before.
    let early = [("12:00", Action::Later)];
    assert_eq!(times(FRIDAY, &early), ["13:00", "17:00", "21:00"]);
}

#[test]
fn a_late_alarm_brings_none_in_a_later_or_after_it() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-25 12:00", AppOpened);
    mavie.owner("2026-12-25 13:20", Action::Later);
    for at in ["2026-12-25 13:30", "2026-12-25 13:50"] {
        let late = mavie.event(at, AlarmFired);
        assert!(about_water(&late.pushes).is_empty(), "{at}");
    }
}
