//! Water is nudged about at 13:00, 17:00 and 21:00, but only while the owner is behind: with no
//! bottle by 13:00 or 17:00, or fewer than two by 21:00. Movement always comes first.

mod common;

use common::{Mavie, is_about_water, pick, sent_on, set_day};
use mavie_rules::{
    Action::{self, AddBottle, CheckIn, SetOff},
    Answer::Skip,
    DayKind::Home,
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    Message::{self, WaterAfternoon, WaterEvening, WaterMidday},
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Outcome, Page, Push,
};
use std::time::Duration;

// The 24th of December 2026 is a Thursday and an Office Day, the 25th a Friday and a Home Day.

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
fn it_comes_at_most_three_times_on_home_days_and_office_days() {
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
        assert!(push.is_declarative());
        assert_eq!(push.opens, Page::Home);
        assert_eq!(push.address(), "/?tapped");
        assert_eq!(push.useful_for, Duration::from_secs(60 * 60), "{at}");
    }
    let json = r#"{"message":"water_midday","opens":"home"}"#;
    assert_eq!(serde_json::to_string(&sent[0].1).unwrap(), json);
}

#[test]
fn none_comes_on_a_day_of_rest_unless_that_is_taken_back_in_time() {
    let rest = |at| (at, Action::Rest);
    assert_eq!(times(FRIDAY, &[rest("10:00")]), Vec::<String>::new());
    assert_eq!(times(THURSDAY, &[rest("15:00")]), ["13:00"]);
    let back = [rest("10:00"), ("13:01", Action::TakeBackSkip)];
    assert_eq!(times(FRIDAY, &back), ["17:00", "21:00"]);
    // "Not today" is only about Movement.
    let skipped = [("10:00", Action::Answer(Skip))];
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

const MEETING: Action = Action::Later;

#[test]
fn in_a_later_it_waits_for_its_end() {
    let told = |steps: &[_]| times(THURSDAY, steps);
    assert_eq!(told(&[("12:50", MEETING)]), ["13:20", "17:00", "21:00"]);
    assert_eq!(told(&[("12:30", MEETING)]), ["13:00", "17:00", "21:00"]);
    // It ended before anything had to wait.
    let early = [("12:50", MEETING), ("12:55", Action::CheckIn(Movement))];
    assert_eq!(told(&early), ["13:00", "17:00", "21:00"]);
    // Like the Nudges for Movement, it stays where the Later moved it.
    let ended = [("12:50", MEETING), ("13:05", Action::CheckIn(Movement))];
    assert_eq!(told(&ended), ["13:20", "17:00", "21:00"]);
    let again = [
        ("12:50", MEETING),
        ("13:05", Action::CheckIn(Movement)),
        ("13:10", MEETING),
    ];
    assert_eq!(told(&again), ["13:40", "17:00", "21:00"]);
    // A bottle in the meantime counts.
    let drank = [("12:50", MEETING), ("13:05", bottles(THURSDAY, 1))];
    assert_eq!(told(&drank), ["21:00"]);
}

#[test]
fn a_later_that_goes_on_never_moves_it_to_a_later_ones_time() {
    let steps = [("16:50", MEETING), ("17:20", MEETING), ("17:50", MEETING)];
    assert_eq!(times(THURSDAY, &steps), ["13:00", "18:20", "21:00"]);
    let all_afternoon = [
        "12:45", "13:15", "13:45", "14:15", "14:45", "15:15", "15:45", "16:15", "16:45",
    ];
    let steps = all_afternoon.map(|at| (at, MEETING));
    assert_eq!(times(THURSDAY, &steps), ["17:15", "21:00"]);
    let evening = [
        "20:45", "21:15", "21:45", "22:15", "22:45", "23:15", "23:45",
    ];
    let steps = evening.map(|at| (at, MEETING));
    assert_eq!(times(THURSDAY, &steps), ["13:00", "17:00"]);
}

#[test]
fn the_evenings_one_never_comes_once_the_meal_question_may() {
    let steps = [("20:45", MEETING), ("21:15", MEETING), ("21:29", MEETING)];
    assert_eq!(times(THURSDAY, &steps), ["13:00", "17:00", "21:45"]);
    let steps = [("20:45", MEETING), ("21:15", MEETING), ("21:45", MEETING)];
    assert_eq!(times(THURSDAY, &steps), ["13:00", "17:00"]);

    // A Later moved it to 21:20.
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 20:00", AppOpened);
    mavie.owner("2026-12-24 20:50", MEETING);
    let late = mavie.clone().event("2026-12-24 21:50", AlarmFired);
    assert_eq!(about_water(&late.pushes), [WaterEvening]);
    assert_eq!(late.pushes[0].useful_for, Duration::from_secs(10 * 60));
    let later = mavie.event("2026-12-24 22:05", AlarmFired);
    let messages: Vec<_> = later.pushes.iter().map(|push| push.message).collect();
    assert_eq!(messages, [Message::Meals]);
}

#[test]
fn a_late_alarm_waits_for_the_later_that_runs_by_then() {
    let after = |began: &str, at: &str| {
        let mut mavie = Mavie::new();
        mavie.event("2026-12-24 12:00", AppOpened);
        mavie.owner(began, MEETING);
        let late = mavie.event(at, AlarmFired);
        assert!(late.pushes.is_empty());
        mavie.local(late.next_wake)
    };
    assert_eq!(
        after("2026-12-24 13:20", "2026-12-24 13:30"),
        "2026-12-24 13:50"
    );
    assert_eq!(
        after("2026-12-24 17:05", "2026-12-24 17:10"),
        "2026-12-24 17:35"
    );
    // Too late to be worth it.
    assert_eq!(
        after("2026-12-24 14:10", "2026-12-24 14:20"),
        "2026-12-24 17:00"
    );
}

#[test]
fn close_to_a_nudge_for_movement_it_is_dropped() {
    // Lunch calls four times from 12:45 to 13:15.
    let lunch = [("10:00", pick(Lunch))];
    assert_eq!(times(FRIDAY, &lunch), ["17:00", "21:00"]);
    // One that went out counts also once the owner moved.
    let moved = [("10:00", pick(Lunch)), ("12:46", CheckIn(Movement))];
    assert_eq!(times(FRIDAY, &moved), ["17:00", "21:00"]);
    // One that will not come doesn't.
    let moved = [("10:00", pick(Lunch)), ("12:44", CheckIn(Movement))];
    assert_eq!(times(FRIDAY, &moved), ["13:00", "17:00", "21:00"]);
    // A Later makes both wait for its end, or moves Movement next to it.
    let after = |at| times(FRIDAY, &[("10:00", pick(AfterWork)), (at, MEETING)]);
    assert_eq!(after("16:50"), ["13:00", "21:00"]);
    assert_eq!(after("16:10"), ["13:00", "21:00"]);
    assert_eq!(after("16:00"), ["13:00", "17:00", "21:00"]);
}

#[test]
fn while_the_owner_sets_off_it_is_dropped() {
    let set_off = |at| times(FRIDAY, &[(at, SetOff)]);
    assert_eq!(set_off("16:30"), ["13:00", "17:00", "21:00"]);
    assert_eq!(set_off("16:31"), ["13:00", "21:00"]);
    assert_eq!(set_off("16:59"), ["13:00", "21:00"]);
}

#[test]
fn during_the_launch_sequence_it_is_dropped_also_if_nothing_called_for_that() {
    // At lunch time the day becomes a Home Day, and lunch is picked just as its last call is over.
    let picked = |at| {
        let steps = [
            ("12:50", MEETING),
            ("13:15", Action::Answer(Skip)),
            ("13:16", set_day(THURSDAY, Home)),
            (at, pick(Lunch)),
        ];
        times(THURSDAY, &steps)
    };
    assert_eq!(picked("13:17"), ["17:00", "21:00"]);
    // The one at 13:20 was out by then.
    assert_eq!(picked("13:21"), ["13:20", "17:00", "21:00"]);

    // One that nobody responds to stays on the home for hours, and stops nothing.
    let ignored = [("10:00", pick(BeforeWork))];
    assert_eq!(times(FRIDAY, &ignored), ["13:00", "17:00", "21:00"]);
}

#[test]
fn a_late_alarm_for_both_sends_only_the_one_for_movement() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:30", pick(Lunch));
    let late = mavie.event("2026-12-25 13:25", AlarmFired);
    let messages: Vec<_> = late.pushes.iter().map(|push| push.message).collect();
    assert_eq!(messages, [Message::NudgeLast]);
    assert_eq!(mavie.local(late.next_wake), "2026-12-25 17:00");
}

#[test]
fn what_an_earlier_version_stored_brings_them_too() {
    let mut mavie = Mavie::stored(r#"{"last_used":"2026-12-24"}"#);
    let alarm = mavie.event("2026-12-24 15:09", AlarmFired);
    assert!(alarm.pushes.is_empty());
    assert_eq!(mavie.local(alarm.next_wake), "2026-12-24 17:00");
}
