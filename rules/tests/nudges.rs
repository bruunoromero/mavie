//! Around the time of a Movement Day, Mavie calls up to four times, until the owner
//! responds.

use crate::common;

use common::{Mavie, SAO_PAULO, free, move_to};
use mavie_rules::{
    Action::{self, CheckIn, Skip, TakeBackSkip, UndoCheckIn},
    Event::{AlarmFired, PhoneGone, PhoneSaved},
    Habit::Movement,
    Message::{self, NudgeAfter, NudgeBefore, NudgeFirst, NudgeLast},
    Outcome, Page, PushTrouble, Screen, SubscriptionFingerprint,
};
use std::time::Duration;

// The 24th is a Thursday, a free day. The next three are Movement Days, and then comes a Monday,
// a free day.

const PHONE: SubscriptionFingerprint = SubscriptionFingerprint(1);

type Sent = Vec<(String, Message)>;

/// The nudges from an event until the end of its day, if every alarm is on time.
fn series(mavie: &mut Mavie, after: Outcome, day: &str) -> Sent {
    mavie.nudges_of(day, after)
}

/// The owner does something on Friday. Tells when nudges follow that day.
fn times_after(mavie: &mut Mavie, at: &str, action: Action) -> Vec<String> {
    let outcome = mavie.owner(&format!("2026-12-25 {at}"), action);
    let sent = series(mavie, outcome, "2026-12-25");
    sent.into_iter().map(|(at, _)| at).collect()
}

/// Mavie with the time 13:00 that Friday, and what an alarm at that time sends.
fn lunch_alarm(at: &str) -> (Mavie, Vec<(Message, Duration)>) {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    let sent = alarm(&mut mavie, at);
    (mavie, sent)
}

fn alarm(mavie: &mut Mavie, at: &str) -> Vec<(Message, Duration)> {
    let pushes = mavie
        .event(&format!("2026-12-25 {at}"), AlarmFired)
        .pushes
        .into_iter();
    pushes.map(|push| (push.message, push.useful_for)).collect()
}

fn minutes(minutes: u64) -> Duration {
    Duration::from_secs(60 * minutes)
}

#[test]
fn they_come_from_a_quarter_of_an_hour_before_the_time_and_then_stop() {
    for (at, times) in [
        ("11:00", ["10:45", "10:55", "11:05", "11:15"]),
        ("13:00", ["12:45", "12:55", "13:05", "13:15"]),
        ("19:00", ["18:45", "18:55", "19:05", "19:15"]),
    ] {
        assert_eq!(
            times_after(&mut Mavie::new(), "09:00", move_to("2026-12-25", at)),
            times
        );
    }
}

#[test]
fn each_one_says_where_the_day_is_and_only_the_first_is_about_what_else_one_does() {
    let mut mavie = Mavie::new();
    let picked = mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));

    let messages: Vec<_> = series(&mut mavie, picked, "2026-12-25")
        .into_iter()
        .map(|(_, message)| message)
        .collect();

    assert_eq!(messages, [NudgeFirst, NudgeBefore, NudgeAfter, NudgeLast]);
}

#[test]
fn they_open_the_home() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));

    let pushes = mavie.event("2026-12-25 12:45", AlarmFired).pushes;

    assert_eq!(pushes[0].opens, Page::Home);
    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&pushes).unwrap(),
        r#"[{"message":"nudge_first","opens":"home"}]"#
    );
}

#[test]
fn a_free_day_gets_none() {
    let mut mavie = Mavie::new();
    let free = free("2026-12-25");
    assert!(times_after(&mut mavie, "09:00", free).is_empty());
}

#[test]
fn a_response_ends_them() {
    for response in [CheckIn(Movement), Skip, free("2026-12-25")] {
        let (mut mavie, first) = lunch_alarm("12:45");
        assert_eq!(first.len(), 1);

        let rest = times_after(&mut mavie, "12:50", response.clone());

        assert!(rest.is_empty(), "after {response:?}");
    }
}

#[test]
fn a_response_before_a_late_alarm_still_counts() {
    for response in [CheckIn(Movement), Skip, move_to("2026-12-25", "19:00")] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
        mavie.owner("2026-12-25 12:46", response.clone());

        assert!(alarm(&mut mavie, "12:47").is_empty(), "after {response:?}");
    }
}

#[test]
fn taking_a_response_back_brings_only_what_is_still_ahead() {
    let (mut mavie, _) = lunch_alarm("12:45");
    mavie.owner("2026-12-25 12:50", CheckIn(Movement));
    let undone = times_after(&mut mavie, "13:00", UndoCheckIn(Movement));
    assert_eq!(undone, ["13:05", "13:15"]);

    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", Skip);
    let taken_back = times_after(&mut mavie, "18:50", TakeBackSkip);
    assert_eq!(taken_back, ["18:55", "19:05", "19:15"]);
}

#[test]
fn each_is_useful_until_the_next_and_the_last_for_half_an_hour() {
    let (mut mavie, first) = lunch_alarm("12:45");
    assert_eq!(first, [(NudgeFirst, minutes(10))]);
    assert_eq!(alarm(&mut mavie, "12:55"), [(NudgeBefore, minutes(10))]);
    assert_eq!(alarm(&mut mavie, "13:05"), [(NudgeAfter, minutes(10))]);
    assert_eq!(alarm(&mut mavie, "13:15"), [(NudgeLast, minutes(30))]);
}

#[test]
fn an_early_or_repeated_alarm_sends_nothing() {
    let (mut mavie, early) = lunch_alarm("12:44");
    assert!(early.is_empty());
    for at in ["12:45", "12:55", "13:05", "13:15"] {
        assert_eq!(alarm(&mut mavie, at).len(), 1, "at {at}");
        assert!(alarm(&mut mavie, at).is_empty(), "again at {at}");
    }
}

#[test]
fn a_late_alarm_sends_only_the_newest_that_is_still_worth_it() {
    for (at, expected) in [
        ("12:54", vec![(NudgeFirst, minutes(1))]),
        ("13:06", vec![(NudgeAfter, minutes(9))]),
        ("13:44", vec![(NudgeLast, minutes(1))]),
        ("13:45", vec![]),
    ] {
        let (mut mavie, sent) = lunch_alarm(at);
        assert_eq!(sent, expected, "at {at}");
        assert!(alarm(&mut mavie, at).is_empty(), "again at {at}");
    }

    // The app is opened before the alarm comes.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    mavie.event("2026-12-25 12:56", PhoneSaved(PHONE));
    assert_eq!(alarm(&mut mavie, "12:57"), [(NudgeFirst, minutes(8))]);
}

#[test]
fn an_alarm_that_comes_only_in_the_silent_hours_sends_nothing() {
    for time in ["11:00", "13:00", "19:00"] {
        for at in ["00:00", "03:59", "04:00", "10:29"] {
            let mut mavie = Mavie::new();
            mavie.owner("2026-12-25 09:00", move_to("2026-12-25", time));

            let late = mavie.event(&format!("2026-12-26 {at}"), AlarmFired);

            assert!(late.pushes.is_empty(), "at {at}");
            // Nor is one put off: the next push is the next day's first one, about water.
            assert_eq!(mavie.local(late.next_wake), "2026-12-26 13:00");
        }
    }
}

#[test]
fn they_follow_the_phone_and_never_come_twice() {
    // An hour further west, it is only 12:00.
    let (mut mavie, _) = lunch_alarm("12:45");
    mavie.event("2026-12-25 12:55", AlarmFired);
    mavie.travel_to("America/Manaus");
    let moved = mavie.event("2026-12-25 12:00", PhoneSaved(PHONE));
    let rest = series(&mut mavie, moved, "2026-12-25");
    assert_eq!(
        rest,
        [
            ("13:05".to_owned(), NudgeAfter),
            ("13:15".to_owned(), NudgeLast)
        ]
    );

    // A day that starts again after all of it, and nobody opens the app again.
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    let there = mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    assert_eq!(series(&mut mavie, there, "2026-12-25").len(), 4);
    mavie.travel_to(SAO_PAULO);
    let back = mavie.event("2026-12-25 02:00", PhoneSaved(PHONE));
    assert!(series(&mut mavie, back, "2026-12-25").is_empty());
}

#[test]
fn travelling_brings_back_neither_one_that_was_missed_nor_the_day_before() {
    // The time came too late for the first one.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 12:50", move_to("2026-12-25", "13:00"));
    assert_eq!(alarm(&mut mavie, "12:55").len(), 1);
    mavie.travel_to("America/Manaus");
    let moved = mavie.event("2026-12-25 11:56", PhoneSaved(PHONE));
    let rest = series(&mut mavie, moved, "2026-12-25");
    assert_eq!(rest[0], ("13:05".to_owned(), NudgeAfter));

    // Across the date line, a whole day back.
    let mut mavie = Mavie::new();
    mavie.travel_to("Pacific/Kiritimati");
    let there = mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    assert_eq!(series(&mut mavie, there, "2026-12-25").len(), 4);
    mavie.owner("2026-12-26 09:00", move_to("2026-12-26", "11:00"));
    let next_day = mavie.event("2026-12-26 10:45", AlarmFired);
    assert_eq!(next_day.pushes.len(), 1);
    mavie.travel_to("Pacific/Honolulu");
    let back = mavie.event("2026-12-25 10:46", PhoneSaved(PHONE));
    assert!(series(&mut mavie, back, "2026-12-25").is_empty());
}

#[test]
fn an_alarm_that_comes_only_the_next_day_starts_that_day_afresh() {
    let (mut mavie, _) = lunch_alarm("09:01");
    mavie.owner("2026-12-25 09:02", move_to("2026-12-26", "13:00"));

    let late = mavie.event("2026-12-26 12:46", AlarmFired);

    // Its first nudge was never planned.
    assert!(late.pushes.is_empty());
    assert_eq!(mavie.local(late.next_wake), "2026-12-26 12:55");
}

/// Whether the home may say that Mavie will call.
fn promises(screen: &Screen, mavie: &Mavie, at: &str) -> bool {
    screen.promises_nudge(None, &mavie.now(&format!("2026-12-25 {at}")))
}

#[test]
fn mavie_promises_to_call_only_until_the_first_step() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-25 08:00", PhoneSaved(PHONE));
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    // A screen that is kept knows it too.
    let kept = mavie.screen("2026-12-25 09:00");
    for (at, expected) in [("09:00", true), ("12:44", true), ("12:45", false)] {
        assert_eq!(promises(&kept, &mavie, at), expected, "at {at}");
        let fresh = mavie.screen(&format!("2026-12-25 {at}"));
        assert_eq!(promises(&fresh, &mavie, at), expected, "at {at}");
    }

    mavie.owner("2026-12-25 09:01", CheckIn(Movement));
    let started = mavie.screen("2026-12-25 09:01");
    assert!(!promises(&started, &mavie, "09:01"));
}

#[test]
fn mavie_promises_nothing_that_no_phone_would_get() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    let without_phone = mavie.screen("2026-12-25 09:00");
    assert!(!promises(&without_phone, &mavie, "09:00"));

    mavie.event("2026-12-25 09:01", PhoneSaved(PHONE));
    let screen = mavie.screen("2026-12-25 09:01");
    assert!(promises(&screen, &mavie, "09:01"));
    // The app warns that this device no longer allows them.
    let now = mavie.now("2026-12-25 09:01");
    assert!(!screen.promises_nudge(Some(PushTrouble::Withdrawn), &now));

    mavie.event("2026-12-25 09:02", PhoneGone(PHONE));
    let broken = mavie.screen("2026-12-25 09:02");
    assert!(!promises(&broken, &mavie, "09:02"));
}
