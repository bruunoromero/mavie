//! The question about meals goes out once a day, at 22:00, unless something keeps it.

mod common;

use common::{Mavie, set_day};
use jiff::ToSpan;
use mavie_rules::{
    Action::{self, AnswerMeals, CheckIn, EndMeeting, InMeeting, Rest, TakeBackSkip},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    MealAnswer, Message, Outcome, Page, Push,
};
use std::time::Duration;

// The 24th of December 2026 is a Thursday and an Office Day, the 25th a Friday and a Home Day.

const FRIDAY: &str = "2026-12-25";

fn ate(answer: MealAnswer) -> Action {
    let day = FRIDAY.parse().unwrap();
    AnswerMeals { day, answer }
}

/// Every push that asks about meals until then, if all alarms are on time.
fn asked(mavie: &mut Mavie, after: Outcome, until: &str) -> Vec<(String, Push)> {
    assert!(after.pushes.is_empty(), "nothing is sent at once");
    let mut sent = mavie.alarms_until(until, after.next_wake);
    sent.retain(|(_, push)| push.message == Message::Meals);
    sent
}

/// When it goes out on Friday, if it does.
fn time_on_friday(mavie: &mut Mavie, after: Outcome) -> Option<String> {
    let asked = asked(mavie, after, "2026-12-26 12:00");
    assert!(asked.len() <= 1, "{asked:?}");
    Some(asked.first()?.0.strip_prefix(FRIDAY)?.trim().to_owned())
}

/// Friday from this time on, on which each of these happens and every alarm is on time. When
/// does the question go out?
fn friday(steps: &[(&str, Action)]) -> Option<String> {
    let mut mavie = Mavie::new();
    let mut last = mavie.event("2026-12-25 09:00", AppOpened);
    let mut sent = Vec::new();
    for (at, action) in steps {
        let at = format!("{FRIDAY} {at}");
        // An alarm of the same minute comes after it.
        let before = mavie.now(&at) - 1.second();
        let before = before.strftime("%Y-%m-%d %H:%M:%S").to_string();
        sent.extend(mavie.alarms_until(&before, last.next_wake));
        last = mavie.owner(&at, action.clone());
    }
    sent.extend(mavie.alarms_until("2026-12-26 12:00", last.next_wake));
    sent.retain(|(_, push)| push.message == Message::Meals);
    assert!(sent.len() <= 1, "{sent:?}");
    Some(sent.first()?.0.strip_prefix(FRIDAY)?.trim().to_owned())
}

#[test]
fn it_goes_out_at_22_00_on_every_day_and_leads_to_the_question() {
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 09:00", AppOpened);

    let asked = asked(&mut mavie, opened, "2026-12-27 23:59");

    let times: Vec<_> = asked.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(
        times,
        [
            "2026-12-24 22:00",
            "2026-12-25 22:00",
            "2026-12-26 22:00",
            "2026-12-27 22:00"
        ]
    );
    let push = &asked[0].1;
    assert_eq!(push.opens, Page::Meals);
    assert!(push.is_declarative());
    assert_eq!(push.address(), "/meals?tapped");
    assert_eq!(push.useful_for, Duration::from_secs(2 * 60 * 60));
    let json = r#"{"message":"meals","opens":"meals"}"#;
    assert_eq!(serde_json::to_string(push).unwrap(), json);
}

#[test]
fn any_answer_from_before_keeps_it_away_that_day() {
    for answer in [MealAnswer::Yes, MealAnswer::KindOf, MealAnswer::No] {
        assert_eq!(friday(&[("21:59", ate(answer))]), None);
    }
    let mut mavie = Mavie::new();
    let answered = mavie.owner("2026-12-25 20:10", ate(MealAnswer::No));
    let asked = asked(&mut mavie, answered, "2026-12-26 23:59");
    assert_eq!(asked[0].0, "2026-12-26 22:00");
}

#[test]
fn it_doesnt_come_on_a_day_of_rest_unless_that_is_taken_back_in_time() {
    assert_eq!(friday(&[("15:00", Rest)]), None);
    let back = [("15:00", Rest), ("21:59", TakeBackSkip)];
    assert_eq!(friday(&back).as_deref(), Some("22:00"));
    // Nothing goes out at once.
    assert_eq!(friday(&[("15:00", Rest), ("22:01", TakeBackSkip)]), None);
    // "Not today" is only about Movement.
    let skipped = friday(&[("12:00", Action::Answer(Skip))]);
    assert_eq!(skipped.as_deref(), Some("22:00"));
}

#[test]
fn it_stops_in_an_absence() {
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 09:00", AppOpened);
    let last = asked(&mut mavie, opened, "2027-01-20 23:59").pop().unwrap();
    assert_eq!(last.0, "2027-01-06 22:00");

    let back = mavie.event("2027-01-21 21:00", AppOpened);
    assert_eq!(asked(&mut mavie, back, "2027-01-21 23:59").len(), 1);
}

#[test]
fn in_a_meeting_it_waits_for_its_end() {
    let told = friday(&[("21:40", InMeeting), ("21:41", CheckIn(Movement))]);
    // The check-in ended the meeting before its time came.
    assert_eq!(told.as_deref(), Some("22:00"));
    // Mavie calls for Movement at the end, and that comes first.
    let told = friday(&[("21:40", InMeeting)]);
    assert_eq!(told.as_deref(), Some("22:40"));
    // Not on what became an Office Day.
    let office = [("21:40", InMeeting), ("21:41", set_day(FRIDAY, Office))];
    assert_eq!(friday(&office).as_deref(), Some("22:10"));
}

#[test]
fn ending_the_meeting_leaves_it_where_the_meeting_moved_it() {
    let office = [("21:40", InMeeting), ("21:41", set_day(FRIDAY, Office))];
    let ended = |at| {
        let mut steps = office.to_vec();
        steps.push((at, EndMeeting));
        friday(&steps)
    };
    assert_eq!(ended("22:05").as_deref(), Some("22:10"));
    // It ended before anything had to wait.
    assert_eq!(ended("21:50").as_deref(), Some("22:00"));
}

#[test]
fn it_stays_half_an_hour_away_from_movement() {
    let meeting = ("21:15", InMeeting);
    // Mavie calls once more at 21:45.
    let nudged = friday(std::slice::from_ref(&meeting));
    assert_eq!(nudged.as_deref(), Some("22:15"));

    // One that went out counts also once the owner moved.
    let moved = [meeting, ("21:46", CheckIn(Movement))];
    assert_eq!(friday(&moved).as_deref(), Some("22:15"));
    // One that will not come any more doesn't move it.
    let moved = [("21:15", InMeeting), ("21:40", CheckIn(Movement))];
    assert_eq!(friday(&moved).as_deref(), Some("22:00"));
    // At 22:00 the one at 21:30 was half an hour ago.
    assert_eq!(friday(&[("21:00", InMeeting)]).as_deref(), Some("22:00"));
}

#[test]
fn what_no_longer_keeps_it_away_doesnt_lose_it() {
    // It waits until 22:40, and at 22:20 nothing is left to wait for.
    let steps = [("21:40", InMeeting), ("22:20", CheckIn(Movement))];
    assert_eq!(friday(&steps).as_deref(), Some("22:40"));
    let steps = [("21:40", InMeeting), ("22:05", Action::Answer(Skip))];
    assert_eq!(friday(&steps).as_deref(), Some("22:40"));
}

#[test]
fn a_second_meeting_moves_it_again() {
    // Mavie calls for Movement at 22:36.
    let steps = [
        ("21:40", InMeeting),
        ("22:05", EndMeeting),
        ("22:06", InMeeting),
    ];
    assert_eq!(friday(&steps).as_deref(), Some("23:06"));
}

#[test]
fn past_midnight_it_doesnt_come() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 21:59", InMeeting);
    mavie.event("2026-12-25 22:29", AlarmFired);
    mavie.owner("2026-12-25 22:40", InMeeting);
    mavie.event("2026-12-25 23:10", AlarmFired);
    let told = mavie.owner("2026-12-25 23:15", InMeeting);
    let called = mavie.clone().event("2026-12-25 23:45", AlarmFired);
    assert_eq!(mavie.local(called.next_wake), "2026-12-26 10:30");
    assert_eq!(time_on_friday(&mut mavie, told), None);
}

#[test]
fn a_late_alarm_still_brings_it_until_midnight_and_only_once() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 21:00", AppOpened);
    let late = mavie.event("2026-12-24 23:30", AlarmFired);
    assert_eq!(late.pushes.len(), 1);
    assert_eq!(late.pushes[0].useful_for, Duration::from_secs(30 * 60));
    let again = mavie.event("2026-12-24 23:30", AlarmFired);
    assert!(again.pushes.is_empty());
    assert_eq!(mavie.local(again.next_wake), "2026-12-25 10:30");

    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 21:00", AppOpened);
    for at in ["2026-12-25 00:00", "2026-12-25 03:00", "2026-12-25 04:30"] {
        let too_late = mavie.event(at, AlarmFired);
        assert!(too_late.pushes.is_empty(), "at {at}");
    }
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 21:00", AppOpened);
    let next = mavie.event("2026-12-25 12:00", AlarmFired);
    assert!(next.pushes.iter().all(|it| it.message != Message::Meals));
    let next = mavie.event("2026-12-25 12:01", AppOpened);
    assert_eq!(time_on_friday(&mut mavie, next).as_deref(), Some("22:00"));
}

#[test]
fn a_late_alarm_waits_for_the_meeting_that_runs_by_then() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 21:00", AppOpened);
    // Its alarm hasn't fired yet. Mavie would call for Movement at 22:32.
    mavie.owner("2026-12-24 22:01", set_day("2026-12-24", Home));
    mavie.owner("2026-12-24 22:02", InMeeting);
    let office = mavie.owner("2026-12-24 22:03", set_day("2026-12-24", Office));
    assert_eq!(mavie.local(office.next_wake), "2026-12-24 23:02");
}

#[test]
fn an_event_between_its_time_and_the_alarm_doesnt_lose_it() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 21:00", AppOpened);
    let opened = mavie.event("2026-12-24 22:00", AppOpened);
    assert!(opened.pushes.is_empty());
    assert_eq!(mavie.local(opened.next_wake), "2026-12-24 22:00");
    let alarm = mavie.event("2026-12-24 22:01", AlarmFired);
    assert_eq!(alarm.pushes.len(), 1);
}

#[test]
fn travelling_brings_it_at_most_once_a_day_by_the_phones_clock() {
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 21:00", AppOpened);
    let first = asked(&mut mavie, opened, "2026-12-24 22:30");
    assert_eq!(first.len(), 1);

    // It is 18:30 there, and 22:00 comes again.
    mavie.travel_to("America/Denver");
    let landed = mavie.event("2026-12-24 18:30", AppOpened);
    let next = asked(&mut mavie, landed, "2026-12-25 22:00");
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].0, "2026-12-25 22:00");

    // Three hours ahead 22:00 is over by the time the owner lands.
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 19:30", AppOpened);
    mavie.travel_to("Europe/Lisbon");
    let landed = mavie.event("2026-12-24 22:40", AppOpened);
    let next = asked(&mut mavie, landed, "2026-12-25 22:00");
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].0, "2026-12-25 22:00");
}
