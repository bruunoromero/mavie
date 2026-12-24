//! The log of a week of test pushes: when each was planned, sent and received, and how
//! many arrived in time.

mod common;

use common::Mavie;
use jiff::{ToSpan, Zoned, civil::DateTime};
use mavie_rules::{
    Action::{SendTest, StartTestWeek, StopTestWeek},
    Arrival::{InTime, Late, NotReceived, NotSent, Waiting},
    Event::{AlarmFired, TestPushReceived, TestPushSent},
    LoggedPush, Outcome, Receipt, TestLog,
};

/// A test week, told by seconds since the planned time of one push after another.
struct Week {
    mavie: Mavie,
    planned: Zoned,
}

impl Week {
    fn started(at: &str) -> Self {
        let mut mavie = Mavie::new();
        let outcome = mavie.owner(at, StartTestWeek);
        Self::waiting_for(mavie, &outcome)
    }

    fn waiting_for(mavie: Mavie, outcome: &Outcome) -> Self {
        let zone = mavie.now("2026-12-24 12:00").time_zone().clone();
        let planned = outcome.next_wake.unwrap().to_zoned(zone);
        Self { mavie, planned }
    }

    /// The local time some seconds after the planned time.
    fn at(&self, seconds: i64) -> DateTime {
        (&self.planned + seconds.seconds()).datetime()
    }

    fn alarm(&mut self, seconds: i64) -> Outcome {
        self.mavie.event(&self.at(seconds).to_string(), AlarmFired)
    }

    fn sent(&mut self, seconds: i64, number: u32) {
        let at = self.at(seconds).to_string();
        self.mavie.event(&at, TestPushSent(number));
    }

    /// The phone reports at once.
    fn received(&mut self, seconds: i64, number: u32) {
        self.reported(seconds, number, seconds);
    }

    fn reported(&mut self, seconds: i64, number: u32, received: i64) {
        let at = self.at(seconds).to_string();
        let receipt = Receipt {
            number,
            arrived_ms_ago: 1000 * (seconds - received),
        };
        self.mavie.event(&at, TestPushReceived(receipt));
    }

    fn logs(&self, seconds: i64) -> Vec<TestLog> {
        self.mavie.screen(&self.at(seconds).to_string()).test_logs
    }

    fn only_push(&self, seconds: i64) -> LoggedPush {
        let logs = self.logs(seconds);
        assert_eq!(logs.len(), 1);
        let [push] = logs[0].pushes.as_slice() else {
            panic!("expected one push, got {:?}", logs[0].pushes);
        };
        push.clone()
    }
}

#[test]
fn the_log_shows_when_a_push_was_planned_sent_and_received() {
    let mut week = Week::started("2026-12-24 15:00");
    assert!(week.logs(-1).is_empty());

    week.alarm(1);
    week.sent(2, 1);
    week.received(5, 1);

    let push = week.only_push(200);
    assert_eq!(push.planned, week.at(0));
    assert_eq!(push.sent, Some(week.at(2)));
    assert_eq!(push.received, Some(week.at(5)));
    assert_eq!(push.arrival, InTime);
}

#[test]
fn two_minutes_count_from_the_planned_time_not_from_the_sending() {
    let mut just_in_time = Week::started("2026-12-24 15:00");
    just_in_time.alarm(60);
    just_in_time.sent(61, 1);
    just_in_time.received(120, 1);
    assert_eq!(just_in_time.only_push(200).arrival, InTime);

    let mut late = Week::started("2026-12-24 15:00");
    late.alarm(60);
    late.sent(61, 1);
    late.received(121, 1);
    assert_eq!(late.only_push(200).arrival, Late);
}

#[test]
fn a_push_that_was_not_sent_is_told_apart_from_one_that_never_arrived() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    assert_eq!(week.only_push(121).arrival, NotSent);

    week.sent(2, 1);
    assert_eq!(week.only_push(121).arrival, NotReceived);
}

#[test]
fn a_push_is_not_judged_before_its_two_minutes_are_over() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    let waiting = week.logs(120).remove(0);
    assert_eq!(waiting.pushes[0].arrival, Waiting);
    assert_eq!((waiting.judged(), waiting.percent_in_time()), (0, None));

    // Not even when it already arrived, or the share would look better than it is.
    week.received(3, 1);
    let arrived = week.logs(120).remove(0);
    assert!(arrived.pushes[0].received.is_some());
    assert_eq!((arrived.judged(), arrived.percent_in_time()), (0, None));

    let over = week.logs(121).remove(0);
    assert_eq!((over.judged(), over.percent_in_time()), (1, Some(100)));
}

#[test]
fn every_push_that_should_have_come_counts_in_the_share() {
    let mut week = Week::started("2026-12-24 15:00");
    // In time, late, never received and never sent, then sixteen in time.
    for number in 1..=20 {
        let outcome = week.alarm(1);
        if number != 4 {
            week.sent(2, number);
        }
        match number {
            2 => week.received(300, number),
            3 | 4 => {}
            _ => week.received(3, number),
        }
        if number < 20 {
            week = Week::waiting_for(week.mavie, &outcome);
        }
    }

    let log = week.logs(200).remove(0);
    let count = |arrival| log.count(arrival);
    assert_eq!(log.judged(), 20);
    assert_eq!(count(InTime), 17);
    assert_eq!((count(Late), count(NotReceived), count(NotSent)), (1, 1, 1));
    assert_eq!(log.percent_in_time(), Some(85));
}

#[test]
fn the_share_is_never_rounded_up() {
    let mut week = Week::started("2026-12-24 15:00");
    for number in 1..=19 {
        let outcome = week.alarm(1);
        if number != 1 {
            week.received(3, number);
        }
        if number < 19 {
            week = Week::waiting_for(week.mavie, &outcome);
        }
    }

    // 18 of 19 is 94.7%, and 95% is what matters.
    assert_eq!(week.logs(200)[0].percent_in_time(), Some(94));
}

#[test]
fn a_receipt_kept_on_the_phone_for_days_counts_from_when_the_push_arrived() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    week.sent(2, 1);
    let two_days = 2 * 24 * 60 * 60;
    assert_eq!(
        week.logs(two_days)[0].pushes.last().unwrap().arrival,
        NotReceived
    );

    week.reported(two_days, 1, 4);

    let first = week.logs(two_days)[0].pushes.last().unwrap().clone();
    assert_eq!(first.arrival, InTime);
    assert_eq!(first.received, Some(week.at(4)));
}

#[test]
fn a_receipt_can_come_before_it_is_known_that_the_push_was_sent() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    week.received(2, 1);
    let before = week.only_push(200);
    assert_eq!((before.sent, before.arrival), (None, InTime));

    week.sent(3, 1);

    let after = week.only_push(200);
    assert_eq!(after.received, Some(week.at(2)));
    assert_eq!((after.sent, after.arrival), (Some(week.at(3)), InTime));
}

#[test]
fn only_the_first_arrival_counts_in_whatever_order_receipts_come() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    week.reported(400, 1, 300);
    week.reported(401, 1, 4);
    week.reported(402, 1, 300);
    week.sent(2, 1);
    week.sent(500, 1);

    let push = week.only_push(600);
    assert_eq!(push.received, Some(week.at(4)));
    assert_eq!(push.sent, Some(week.at(2)));
}

#[test]
fn a_receipt_for_an_unknown_push_changes_nothing() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    let before = week.logs(200);

    for number in [0, 2, u32::MAX] {
        week.received(3, number);
        week.sent(3, number);
    }

    assert_eq!(week.logs(200), before);
}

#[test]
fn the_phone_tells_how_long_ago_a_push_arrived() {
    let receipt: Receipt = serde_json::from_str(r#"{"number":1,"arrived_ms_ago":4000}"#).unwrap();
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);

    // What frontend/service-worker.js sends. The phone's clock doesn't matter that way.
    let at = week.at(9).to_string();
    week.mavie.event(&at, TestPushReceived(receipt));

    assert_eq!(week.only_push(200).received, Some(week.at(5)));
}

#[test]
fn an_arrival_before_the_planned_time_is_no_proof() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    week.sent(2, 1);

    // As from an older test, whose numbers were forgotten.
    week.reported(10, 1, -61);
    for arrived_ms_ago in [i64::MAX, i64::MAX / 1_000_000] {
        let receipt = Receipt {
            number: 1,
            arrived_ms_ago,
        };
        let at = week.at(10).to_string();
        week.mavie.event(&at, TestPushReceived(receipt));
    }
    assert_eq!(week.only_push(200).received, None);

    week.reported(11, 1, 5);
    assert_eq!(week.only_push(200).received, Some(week.at(5)));
}

#[test]
fn a_phone_whose_clock_was_set_meanwhile_is_believed_within_what_is_possible() {
    let mut set_forward = Week::started("2026-12-24 15:00");
    set_forward.alarm(1);
    set_forward.reported(3, 1, -5);
    assert_eq!(set_forward.only_push(200).received, Some(set_forward.at(0)));

    // It did arrive, at the latest now, however far the clock went back.
    let mut set_back = Week::started("2026-12-24 15:00");
    set_back.alarm(1);
    set_back.reported(300, 1, 7200);
    let push = set_back.only_push(400);
    assert_eq!(
        (push.received, push.arrival),
        (Some(set_back.at(300)), Late)
    );
}

#[test]
fn a_test_sent_by_hand_is_not_in_the_log() {
    let mut week = Week::started("2026-12-24 15:00");
    week.mavie.owner("2026-12-24 15:01", SendTest);
    assert!(week.logs(-1).is_empty());

    week.alarm(1);
    let at = week.at(5).to_string();
    week.mavie.owner(&at, SendTest);
    assert_eq!(week.logs(200)[0].judged(), 1);
}

#[test]
fn each_week_has_its_own_log_newest_first() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    week.sent(2, 1);
    let (stop, start) = (week.at(3).to_string(), week.at(4).to_string());
    week.mavie.owner(&stop, StopTestWeek);

    // Until the new week has a push, only the old one shows.
    let started = week.mavie.owner(&start, StartTestWeek);
    let mut week = Week::waiting_for(week.mavie, &started);
    assert_eq!(week.logs(-1).len(), 1);
    week.alarm(1);
    week.received(4, 2);

    let logs = week.logs(200);
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0].percent_in_time(), Some(100));
    assert_eq!(logs[0].pushes[0].planned, week.at(0));
    assert_eq!(logs[1].percent_in_time(), Some(0));
}

#[test]
fn pushes_that_no_alarm_came_for_are_in_the_log_as_not_sent() {
    let mut week = Week::started("2026-12-24 04:00");

    let logs = week.mavie.screen("2026-12-25 04:00").test_logs;
    assert_eq!((logs[0].judged(), logs[0].count(NotSent)), (6, 6));

    // The alarm that comes at last gives them the same place.
    week.mavie.event("2026-12-25 04:00", AlarmFired);
    assert_eq!(week.mavie.screen("2026-12-25 04:00").test_logs, logs);
}

#[test]
fn stopping_does_not_hide_a_push_that_should_have_come() {
    let mut week = Week::started("2026-12-24 15:00");
    let at = week.at(300).to_string();
    week.mavie.owner(&at, StopTestWeek);
    assert_eq!(week.only_push(301).arrival, NotSent);

    // One that still had time was only cancelled.
    let mut week = Week::started("2026-12-24 15:00");
    let at = week.at(30).to_string();
    week.mavie.owner(&at, StopTestWeek);
    assert!(week.logs(301).is_empty());
}

#[test]
fn the_log_follows_the_phone_to_another_time_zone() {
    let mut week = Week::started("2026-12-24 15:00");
    week.alarm(1);
    week.received(3, 1);
    let there = week.logs(200)[0].pushes[0].planned;

    week.mavie.travel_to("Asia/Tokyo");

    let logs = week.mavie.screen("2026-12-25 12:00").test_logs;
    let first = logs[0].pushes.last().unwrap();
    assert_eq!(first.planned, there + 12.hours());
}

#[test]
fn pushes_stored_before_there_was_a_log_stay_readable() {
    let mavie = Mavie::stored(
        r#"{"test_weeks":{"running":null,"pushes":[{"number":1,"planned":"2026-12-24T18:00:00Z"}]}}"#,
    );

    let logs = mavie.screen("2026-12-24 16:00").test_logs;

    assert_eq!(logs[0].pushes[0].planned.to_string(), "2026-12-24T15:00:00");
}
