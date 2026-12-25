//! The questions, the nudges and the pushes about other habits come while a week of test pushes
//! runs, and must leave it exactly as it was.

mod common;

use common::{Mavie, is_about_another_habit};
use jiff::{Timestamp, tz::TimeZone};
use mavie_rules::{
    Action::{self, CheckIn},
    Answer::Skip,
    Arrival::{InTime, NotReceived, NotSent},
    Event::{AlarmFired, PhoneSaved, TestPushReceived, TestPushSent},
    Habit::Movement,
    Message, MovementSlot, Outcome, Receipt, Setting, SubscriptionFingerprint, WaterTime,
};

/// A running week as the version before Home Days stored it, on Thursday the 24th at 19:37.
const RUNNING: &str = r#"{"check_ins":[],"test_weeks":{"running":{"started":"2026-12-24T15:25:00Z","ends":"2026-12-31T15:25:00Z","next_push":"2026-12-25T00:54:00Z"},"pushes":[{"number":1,"planned":"2026-12-24T16:15:00Z","week":"2026-12-24T15:25:00Z","sent":null,"received":null},{"number":2,"planned":"2026-12-24T19:09:00Z","week":"2026-12-24T15:25:00Z","sent":null,"received":null},{"number":3,"planned":"2026-12-24T20:20:00Z","week":"2026-12-24T15:25:00Z","sent":null,"received":null},{"number":4,"planned":"2026-12-24T22:37:00Z","week":"2026-12-24T15:25:00Z","sent":null,"received":null}]},"fuel":[],"notes_of_days":{"2026-12-23":null,"2026-12-24":null},"last_celebration":null,"phone":null}"#;

/// What that version sent from then on, and with which number. Two of them come at 10:30, one
/// on a Friday, which is a Home Day, and one on a Wednesday, which isn't.
const TEST_PUSHES: [(&str, u32); 38] = [
    ("2026-12-24 21:54", 5),
    ("2026-12-25 10:30", 6),
    ("2026-12-25 13:10", 7),
    ("2026-12-25 15:54", 8),
    ("2026-12-25 17:16", 9),
    ("2026-12-25 20:06", 10),
    ("2026-12-25 22:08", 11),
    ("2026-12-26 10:46", 12),
    ("2026-12-26 14:22", 13),
    ("2026-12-26 16:35", 14),
    ("2026-12-26 18:01", 15),
    ("2026-12-26 20:28", 16),
    ("2026-12-26 22:24", 17),
    ("2026-12-27 11:49", 18),
    ("2026-12-27 13:09", 19),
    ("2026-12-27 15:59", 20),
    ("2026-12-27 18:03", 21),
    ("2026-12-27 20:38", 22),
    ("2026-12-27 21:45", 23),
    ("2026-12-28 10:38", 24),
    ("2026-12-28 14:16", 25),
    ("2026-12-28 15:19", 26),
    ("2026-12-28 18:32", 27),
    ("2026-12-28 19:52", 28),
    ("2026-12-28 22:05", 29),
    ("2026-12-29 10:40", 30),
    ("2026-12-29 14:11", 31),
    ("2026-12-29 16:12", 32),
    ("2026-12-29 18:45", 33),
    ("2026-12-29 20:02", 34),
    ("2026-12-29 22:14", 35),
    ("2026-12-30 10:30", 36),
    ("2026-12-30 12:50", 37),
    ("2026-12-30 15:08", 38),
    ("2026-12-30 17:18", 39),
    ("2026-12-30 20:38", 40),
    ("2026-12-30 22:39", 41),
    ("2026-12-31 10:37", 42),
];

const HOME_DAYS_LEFT: [&str; 4] = [
    "2026-12-25 10:30",
    "2026-12-26 10:30",
    "2026-12-27 10:30",
    "2026-12-29 10:30",
];

fn local(wake: Option<Timestamp>) -> String {
    let zone = TimeZone::get(common::SAO_PAULO).unwrap();
    let at = wake.unwrap().to_zoned(zone);
    at.strftime("%Y-%m-%d %H:%M").to_string()
}

/// The new version takes over while the week runs, and the owner opens the app.
fn taken_over() -> (Mavie, Outcome) {
    let mut mavie = Mavie::stored(RUNNING);
    let phone = PhoneSaved(SubscriptionFingerprint(1));
    let opened = mavie.event("2026-12-24 20:00", phone);
    assert!(opened.pushes.is_empty());
    (mavie, opened)
}

/// Lets every alarm fire on time until the week ends, nudges too, with a phone that gets each
/// push at once. Tells when each test push went out, with its number, and when each question did.
fn whole_week() -> (Mavie, Vec<(String, u32)>, Vec<String>) {
    let (mut mavie, opened) = taken_over();
    let mut wake = opened.next_wake;
    let (mut tests, mut questions) = (Vec::new(), Vec::new());
    let mut nudges = 0;
    while mavie.screen(&local(wake)).test_week_ends.is_some() {
        let at = local(wake);
        let outcome = mavie.event(&at, AlarmFired);
        wake = outcome.next_wake;
        for push in outcome.pushes {
            let Some(number) = push.test_push else {
                if is_about_another_habit(&push) {
                    continue;
                }
                // Nobody checks in, so the last one is a Comeback.
                if matches!(push.message, Message::Question | Message::Comeback) {
                    questions.push(at.clone());
                } else {
                    nudges += 1;
                }
                continue;
            };
            tests.push((at.clone(), number));
            let arrived_ms_ago = 0;
            let receipt = Receipt {
                number,
                arrived_ms_ago,
            };
            mavie.event(&format!("{at}:01"), TestPushSent(number));
            let told = mavie.event(&format!("{at}:02"), TestPushReceived(receipt));
            wake = told.next_wake;
        }
    }
    // On each of the Home Days left, which get no answer.
    assert_eq!(nudges, 4 * HOME_DAYS_LEFT.len());
    (mavie, tests, questions)
}

#[test]
fn every_test_push_keeps_its_time_and_its_number() {
    let (_, tests, questions) = whole_week();

    let tests: Vec<_> = tests.iter().map(|(at, n)| (at.as_str(), *n)).collect();
    assert_eq!(tests, TEST_PUSHES);
    assert_eq!(questions, HOME_DAYS_LEFT);
}

#[test]
fn the_log_holds_nothing_but_the_test_pushes() {
    let (mavie, ..) = whole_week();

    let logs = mavie.screen("2026-12-31 13:00").test_logs;

    assert_eq!(logs.len(), 1);
    let (tests, before) = logs[0].pushes.split_at(TEST_PUSHES.len());
    let planned: Vec<_> = tests.iter().rev().map(|push| push.planned).collect();
    let expected = TEST_PUSHES.map(|(at, _)| mavie.now(at).datetime());
    assert_eq!(planned, expected);
    assert!(tests.iter().all(|push| push.arrival == InTime));
    // Those from before, which this phone never reported.
    assert_eq!(before.len(), 4);
}

#[test]
fn when_both_are_due_at_once_both_go_out_and_the_test_push_goes_first() {
    let (mut mavie, _) = taken_over();
    mavie.event("2026-12-24 21:54", AlarmFired);

    let outcome = mavie.event("2026-12-25 10:30", AlarmFired);

    let sent: Vec<_> = outcome
        .pushes
        .iter()
        .map(|push| (push.message, push.test_push))
        .collect();
    assert_eq!(sent, [(Message::Test, Some(6)), (Message::Question, None)]);
    let again = mavie.event("2026-12-25 10:30", AlarmFired);
    assert!(again.pushes.is_empty());
    let next = mavie.next_test_push(again.next_wake).unwrap();
    assert_eq!(next, mavie.now("2026-12-25 13:10"));
}

#[test]
fn one_late_alarm_for_both_treats_each_by_its_own_rule() {
    // The question was planned for 10:30 and the test push for 10:46, on the 26th.
    for (at, tests, arrival) in [
        ("2026-12-26 10:50", vec![Some(12), None], NotReceived),
        ("2026-12-26 11:02", vec![None], NotSent),
    ] {
        let (mut mavie, _) = taken_over();
        mavie.event("2026-12-25 23:00", AlarmFired);

        let outcome = mavie.event(at, AlarmFired);
        for number in outcome.pushes.iter().filter_map(|push| push.test_push) {
            mavie.event(at, TestPushSent(number));
        }

        let sent: Vec<_> = outcome.pushes.iter().map(|push| push.test_push).collect();
        assert_eq!(sent, tests, "at {at}");
        let next = mavie.clone().next_test_push(outcome.next_wake).unwrap();
        assert_eq!(next, mavie.now("2026-12-26 14:22"));
        let log = mavie.screen("2026-12-26 11:30").test_logs.remove(0);
        assert_eq!(log.pushes.len(), 12);
        assert_eq!(log.pushes[0].arrival, arrival, "at {at}");
    }
}

#[test]
fn a_question_alone_leaves_the_log_as_it_was() {
    let (mut mavie, _) = taken_over();
    mavie.event("2026-12-26 23:00", AlarmFired);
    let before = mavie.screen("2026-12-27 10:31").test_logs;

    let outcome = mavie.event("2026-12-27 10:30", AlarmFired);

    assert_eq!(outcome.pushes.len(), 1);
    assert_eq!(outcome.pushes[0].message, Message::Question);
    assert_eq!(local(outcome.next_wake), "2026-12-27 11:49");
    assert_eq!(mavie.screen("2026-12-27 10:31").test_logs, before);
}

#[test]
fn a_question_that_need_not_be_asked_changes_no_test_push_either() {
    for action in [Action::Answer(Skip), CheckIn(Movement)] {
        let (mut mavie, _) = taken_over();
        mavie.event("2026-12-24 21:54", AlarmFired);
        mavie.owner("2026-12-25 09:00", action);

        let outcome = mavie.event("2026-12-25 10:30", AlarmFired);

        assert_eq!(outcome.pushes.len(), 1);
        assert_eq!(outcome.pushes[0].test_push, Some(6));
        let next = mavie.next_test_push(outcome.next_wake).unwrap();
        assert_eq!(next, mavie.now("2026-12-25 13:10"));
    }
}

#[test]
fn no_setting_changes_a_test_push_or_its_silent_hours() {
    let clock = common::clock;
    let which = WaterTime::Evening;
    let late = clock("23:30");
    let settings = [
        Setting::SlotTime {
            slot: MovementSlot::BeforeWork,
            at: clock("11:30"),
        },
        // At 10:30 and 10:37 the owner's own silence would keep test pushes away, and late in the
        // evening too.
        Setting::SilentUntil(clock("10:45")),
        Setting::MealsAt(clock("21:00")),
        Setting::WaterTime {
            which,
            at: clock("20:00"),
        },
        Setting::MealsAt(clock("21:00")),
        Setting::SilentFrom(clock("22:00")),
        Setting::MealsAt(late),
    ];
    let (mut mavie, mut last) = taken_over();
    for setting in settings {
        last = mavie.owner("2026-12-24 20:01", Action::Set(setting));
        assert!(last.pushes.is_empty());
    }
    let set = mavie.screen("2026-12-24 20:01").settings;
    assert_eq!(set.silence.from, clock("22:00"));
    assert_eq!(set.silence.until, clock("10:45"));

    let sent = mavie.alarms_until("2026-12-31 12:00", last.next_wake);

    let tests = sent.iter().filter_map(|(at, push)| {
        let number = push.test_push?;
        Some((at.as_str(), number))
    });
    assert_eq!(tests.collect::<Vec<_>>(), TEST_PUSHES);
}
