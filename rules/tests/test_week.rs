//! One tap starts a week of test pushes, sent while the app is closed.

mod common;

use common::{Mavie, set_day};
use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{date, time},
    tz::TimeZone,
};
use mavie_rules::{
    Action::{CheckIn, StartTestWeek, StopTestWeek},
    DayKind,
    Event::{AlarmFired, PhoneSaved},
    Habit::Movement,
    Message, Page, SubscriptionFingerprint,
};
use std::time::Duration;

const PHONE: SubscriptionFingerprint = SubscriptionFingerprint(1);

fn local(wake: Option<Timestamp>) -> String {
    later(wake, 0)
}

/// The local time in São Paulo some minutes after a wake time.
fn later(wake: Option<Timestamp>, minutes: i64) -> String {
    let zone = TimeZone::get(common::SAO_PAULO).unwrap();
    let at = wake.unwrap().to_zoned(zone) + minutes.minutes();
    at.datetime().to_string()
}

/// Lets every alarm fire on time, and tells when a test push was sent.
fn sent_on_time(mavie: &mut Mavie, mut wake: Option<Timestamp>) -> Vec<Zoned> {
    let mut sent = Vec::new();
    while let Some(at) = mavie.next_test_push(wake) {
        assert!(sent.len() < 100, "the test never ends");
        let outcome = mavie.event(&at.datetime().to_string(), AlarmFired);
        sent.push(at);
        wake = outcome.next_wake;
    }
    sent
}

#[test]
fn a_week_brings_about_six_pushes_a_day_and_ends_by_itself() {
    let mut mavie = Mavie::new();

    let started = mavie.owner("2026-12-24 15:00", StartTestWeek);
    assert!(started.pushes.is_empty());
    let sent = sent_on_time(&mut mavie, started.next_wake);

    assert!((40..=44).contains(&sent.len()), "{} pushes", sent.len());
    for day in 25..=30 {
        let that_day = sent.iter().filter(|at| at.day() == day).count();
        assert_eq!(that_day, 6, "on day {day}");
    }
    assert!(*sent.last().unwrap() < mavie.now("2026-12-31 15:00"));
}

#[test]
fn pushes_come_at_varied_times_but_never_between_midnight_and_10_30() {
    let mut mavie = Mavie::new();

    let started = mavie.owner("2026-12-24 15:00", StartTestWeek);
    let sent = sent_on_time(&mut mavie, started.next_wake);

    assert!(sent.iter().all(|at| at.time() >= time(10, 30, 0, 0)));
    let first_of_each_day: std::collections::BTreeSet<_> = (25..=30)
        .map(|day| sent.iter().find(|at| at.day() == day).unwrap().time())
        .collect();
    assert!(first_of_each_day.len() >= 4, "{first_of_each_day:?}");
    for pair in sent.windows(2) {
        assert!(pair[1] >= &pair[0] + 30.minutes(), "{pair:?}");
    }
}

#[test]
fn a_phone_that_was_offline_never_gets_a_late_push_after_midnight() {
    let mut mavie = Mavie::new();
    let mut wake = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;
    let hour = Duration::from_secs(60 * 60);
    let mut cut_short = 0;

    while let Some(at) = mavie.next_test_push(wake) {
        let outcome = mavie.event(&at.datetime().to_string(), AlarmFired);
        let useful_for = outcome.pushes[0].useful_for;
        if at.hour() < 23 {
            assert_eq!(useful_for, hour, "at {at}");
        } else {
            let until = &at + useful_for;
            assert_eq!(until.time(), time(0, 0, 0, 0), "at {at}");
            assert_eq!(until.date(), at.date().tomorrow().unwrap());
            cut_short += 1;
        }
        wake = outcome.next_wake;
    }

    assert!(cut_short > 0, "no push came after 23:00");
}

#[test]
fn each_push_opens_the_notifications_page_and_has_its_own_number() {
    let mut mavie = Mavie::new();
    let first = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;

    let one = mavie.event(&local(first), AlarmFired);
    let next = mavie.next_test_push(one.next_wake).unwrap();
    let two = mavie.event(&next.datetime().to_string(), AlarmFired);

    assert_eq!(one.pushes[0].message, Message::Test);
    assert_eq!(one.pushes[0].opens, Page::Notifications);
    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&one.pushes[0]).unwrap(),
        r#"{"message":"test","opens":"notifications","test_push":1}"#
    );
    assert_eq!(two.pushes[0].test_push, Some(2));
}

#[test]
fn a_repeated_alarm_sends_nothing_again() {
    let mut mavie = Mavie::new();
    let due = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;
    let first = mavie.event(&local(due), AlarmFired);
    assert_eq!(first.pushes.len(), 1);

    let again = mavie.event(&local(due), AlarmFired);

    assert!(again.pushes.is_empty());
    assert_eq!(again.next_wake, first.next_wake);
}

#[test]
fn an_early_alarm_waits_for_the_planned_time() {
    let mut mavie = Mavie::new();
    let due = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;

    let early = mavie.event(&later(due, -1), AlarmFired);

    assert!(early.pushes.is_empty());
    assert_eq!(early.next_wake, due);
}

#[test]
fn a_push_a_few_minutes_late_is_still_sent_once() {
    let mut mavie = Mavie::new();
    let due = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;

    let late = mavie.event(&later(due, 10), AlarmFired);
    let again = mavie.event(&later(due, 11), AlarmFired);

    assert_eq!(late.pushes.len(), 1);
    assert!(again.pushes.is_empty());
}

#[test]
fn after_hours_without_alarms_the_missed_pushes_are_dropped_but_keep_their_numbers() {
    let mut mavie = Mavie::new();
    let started = mavie.owner("2026-12-24 04:00", StartTestWeek);
    let first = mavie.event(&local(started.next_wake), AlarmFired);
    assert_eq!(first.pushes[0].test_push, Some(1));

    // The other five of that day never came.
    let morning = mavie.event("2026-12-25 09:00", AlarmFired);
    let next = mavie.next_test_push(morning.next_wake).unwrap();
    let next = mavie.event(&next.datetime().to_string(), AlarmFired);

    assert!(morning.pushes.is_empty());
    assert!(morning.next_wake.unwrap() >= mavie.now("2026-12-25 10:30").timestamp());
    assert_eq!(next.pushes[0].test_push, Some(7));
}

#[test]
fn an_alarm_after_the_whole_week_ends_the_test_silently() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 15:00", StartTestWeek);

    let outcome = mavie.event("2027-01-10 15:00", AlarmFired);

    assert!(outcome.pushes.iter().all(|push| push.test_push.is_none()));
    assert_eq!(mavie.next_test_push(outcome.next_wake), None);
}

#[test]
fn starting_twice_is_one_test() {
    let mut mavie = Mavie::new();
    let started = mavie.owner("2026-12-24 15:00", StartTestWeek);

    let again = mavie.owner("2026-12-24 15:01", StartTestWeek);

    assert_eq!(again.next_wake, started.next_wake);
}

#[test]
fn a_check_in_leaves_the_next_push_as_planned() {
    let mut mavie = Mavie::new();
    let due = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;

    let before = mavie.owner("2026-12-24 15:01", CheckIn(Movement));
    assert_eq!(before.next_wake, due);

    // Opened just before a late alarm: the push is still due.
    let after = mavie.owner(&later(due, 5), CheckIn(Movement));
    assert!(after.pushes.is_empty());
    assert_eq!(after.next_wake, due);
}

#[test]
fn stopping_sends_nothing_more() {
    let mut mavie = Mavie::new();
    let due = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;

    let stopped = mavie.owner("2026-12-24 15:01", StopTestWeek);
    let leftover = mavie.event(&local(due), AlarmFired);

    assert_eq!(mavie.next_test_push(stopped.next_wake), None);
    assert!(leftover.pushes.is_empty());
    assert_eq!(mavie.next_test_push(leftover.next_wake), None);
}

#[test]
fn a_new_test_after_stopping_never_reuses_a_number() {
    let mut mavie = Mavie::new();
    let started = mavie.owner("2026-12-24 15:00", StartTestWeek);
    let first = mavie.event(&local(started.next_wake), AlarmFired);
    assert_eq!(first.pushes[0].test_push, Some(1));

    mavie.owner(&later(started.next_wake, 1), StopTestWeek);
    let restarted = mavie.owner(&later(started.next_wake, 2), StartTestWeek);
    let next = mavie.next_test_push(restarted.next_wake).unwrap();
    let next = mavie.event(&next.datetime().to_string(), AlarmFired);

    assert_eq!(next.pushes[0].test_push, Some(2));
}

#[test]
fn a_new_test_has_other_times() {
    let first_two_days = |start: &str| {
        let mut mavie = Mavie::new();
        let started = mavie.owner(start, StartTestWeek);
        let sent = sent_on_time(&mut mavie, started.next_wake);
        sent[..12].to_vec()
    };

    assert_ne!(
        first_two_days("2026-12-24 04:00"),
        first_two_days("2026-12-24 04:01")
    );
}

#[test]
fn the_screen_tells_until_which_day_the_test_runs() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.screen("2026-12-24 14:59").test_week_ends, None);

    let started = mavie.owner("2026-12-24 15:00", StartTestWeek);
    let running = mavie.screen("2026-12-24 15:00");
    assert_eq!(running.test_week_ends, Some(date(2026, 12, 31)));
    assert!(running.has_pushes_in_silence());

    sent_on_time(&mut mavie, started.next_wake);
    let over = mavie.screen("2026-12-31 15:00");
    assert_eq!(over.test_week_ends, None);
    assert!(!over.has_pushes_in_silence());
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_start_or_stop_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 15:00");
    let before = mavie.screen("2026-12-24 15:01");
    assert!(before.lacks(&StartTestWeek, &tapped));
    assert!(!before.lacks(&StopTestWeek, &tapped));

    mavie.owner("2026-12-24 15:00", StartTestWeek);

    let after = mavie.screen("2026-12-24 15:01");
    assert!(!after.lacks(&StartTestWeek, &tapped));
    assert!(after.lacks(&StopTestWeek, &tapped));
}

#[test]
fn pushes_follow_the_phone_to_another_time_zone() {
    let mut mavie = Mavie::new();
    let due = mavie
        .owner("2026-12-24 15:00", StartTestWeek)
        .next_wake
        .unwrap();
    assert!(due < mavie.now("2026-12-24 18:00").timestamp());

    // Lands where it is already 02:00 the next day, and opens the app.
    mavie.travel_to("Asia/Tokyo");
    let opened = mavie.event("2026-12-25 02:00", PhoneSaved(PHONE));
    let next = opened.next_wake.unwrap();

    assert!(opened.pushes.is_empty());
    assert!(next >= mavie.now("2026-12-25 10:30").timestamp());
    assert!(next < mavie.now("2026-12-25 12:15").timestamp());
}

#[test]
fn travelling_west_does_not_bring_back_or_miss_pushes() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    mavie.owner("2026-12-24 04:00", StartTestWeek);
    let night = mavie.event("2026-12-24 23:59", AlarmFired);
    assert!(night.pushes.iter().all(|push| push.test_push.is_none()));

    // The same night in Tokyo is the afternoon in São Paulo.
    mavie.travel_to(common::SAO_PAULO);
    let opened = mavie.event("2026-12-24 17:00", PhoneSaved(PHONE));
    let next = mavie.event(&local(opened.next_wake), AlarmFired);

    assert!(opened.next_wake.unwrap() < mavie.now("2026-12-24 21:30").timestamp());
    // Six passed in Tokyo, and none in between.
    assert_eq!(next.pushes[0].test_push, Some(7));
}

#[test]
fn a_late_push_is_dropped_where_it_is_already_night() {
    let mut mavie = Mavie::new();
    let due = mavie.owner("2026-12-24 15:00", StartTestWeek).next_wake;
    let late = later(due, 5);
    let abroad = mavie
        .now(&late)
        .with_time_zone(TimeZone::get("Asia/Tokyo").unwrap());

    mavie.travel_to("Asia/Tokyo");
    let outcome = mavie.event(&abroad.datetime().to_string(), AlarmFired);

    assert!(outcome.pushes.is_empty());
}

#[test]
fn what_was_stored_before_there_were_test_weeks_stays_readable() {
    let mut mavie = Mavie::stored(r#"{"check_ins":[{"habit":"movement","day":"2026-12-24"}]}"#);

    let started = mavie.owner("2026-12-24 15:00", StartTestWeek);

    assert!(started.next_wake.is_some());
    assert!(mavie.screen("2026-12-24 15:01").checked_in);
}

/// The state and the times are those of the version before there were Home Days.
#[test]
fn a_test_week_from_before_there_were_home_days_goes_on_as_planned() {
    let mut mavie = Mavie::stored(
        r#"{"check_ins":[{"habit":"movement","day":"2026-12-24"}],"test_weeks":{"running":{"started":"2026-12-24T18:00:00Z","ends":"2026-12-31T18:00:00Z","next_push":"2026-12-25T02:06:00Z"},"pushes":[{"number":1,"planned":"2026-12-24T19:06:00Z","week":"2026-12-24T18:00:00Z","sent":"2026-12-24T19:06:00Z","received":null}]},"fuel":[],"notes_of_days":{"2026-12-23":null,"2026-12-24":null},"last_celebration":"leaves","phone":null}"#,
    );
    let logs = mavie.screen("2026-12-24 23:00").test_logs;

    let mut next_wake = None;
    for day in ["2026-12-24", "2026-12-25", "2026-12-26"] {
        for kind in [DayKind::Home, DayKind::Office] {
            let flipped = mavie.owner("2026-12-24 23:00", set_day(day, kind));
            assert!(flipped.pushes.is_empty());
            next_wake = flipped.next_wake;
        }
    }
    assert_eq!(mavie.screen("2026-12-24 23:00").test_logs, logs);

    let sent = sent_on_time(&mut mavie, next_wake);
    let times: Vec<_> = sent.iter().map(|at| at.datetime().to_string()).collect();
    assert_eq!(
        times[..7],
        [
            "2026-12-24T23:06:00",
            "2026-12-25T11:05:00",
            "2026-12-25T13:13:00",
            "2026-12-25T15:16:00",
            "2026-12-25T18:09:00",
            "2026-12-25T19:43:00",
            "2026-12-25T22:09:00",
        ]
    );
    assert_eq!(times.len(), 39);
    assert_eq!(times[38], "2026-12-31T13:35:00");
}
