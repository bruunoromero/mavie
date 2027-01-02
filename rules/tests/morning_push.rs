//! The Comeback comes as a push when the silent hours end, on the Movement Days of a Lapse.

use crate::common;

use common::{Mavie, free, is_about_another_habit, move_to};
use jiff::Timestamp;
use mavie_rules::{
    Action::{self, CheckIn, Later, Skip, TakeBackSkip, UndoCheckIn},
    Event::{AlarmFired, PhoneSaved},
    Habit::Movement,
    Message, Page, Push, SubscriptionFingerprint,
};
use std::time::Duration;

// The 24th is a Thursday, a free day. The next three are Movement Days, and then come a Monday,
// which isn't one, and a Tuesday, which is.

const PHONE: SubscriptionFingerprint = SubscriptionFingerprint(1);

/// Mavie with three Movement Days since the 18th on which nobody moved.
fn in_lapse() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-18 09:00", AlarmFired);
    mavie
}

/// Opens the app, and tells for when the next one is planned.
fn planned(mavie: &mut Mavie, local_time: &str) -> String {
    let wake = mavie.event(local_time, PhoneSaved(PHONE)).next_wake;
    next_comeback(mavie, wake)
}

/// When the next one goes out if every alarm from `wake` on is on time and nothing else
/// happens. Nudges can come before it.
fn next_comeback(mavie: &Mavie, wake: Option<Timestamp>) -> String {
    comebacks(mavie, wake).swap_remove(0)
}

fn comebacks(mavie: &Mavie, wake: Option<Timestamp>) -> Vec<String> {
    let sent = mavie.clone().alarms_until("2027-01-04 12:00", wake);
    let comebacks = sent.into_iter().filter(|(_, push)| is_comeback(push));
    comebacks.map(|(at, _)| at).collect()
}

fn is_comeback(push: &Push) -> bool {
    push.message == Message::Comeback
}

/// Opens the app on the evening before the 25th, and then lets an alarm fire. Tells what it
/// asked.
fn alarm(mavie: &mut Mavie, local_time: &str) -> Vec<Push> {
    assert_eq!(planned(mavie, "2026-12-24 20:00"), "2026-12-25 10:30");
    let pushes = mavie.event(local_time, AlarmFired).pushes;
    pushes.into_iter().filter(is_comeback).collect()
}

#[test]
fn it_goes_out_at_half_past_ten_on_movement_days_only() {
    let mut mavie = in_lapse();
    let opened = mavie.event("2026-12-24 09:00", PhoneSaved(PHONE));

    assert_eq!(
        comebacks(&mavie, opened.next_wake),
        [
            "2026-12-25 10:30",
            "2026-12-26 10:30",
            "2026-12-27 10:30",
            "2026-12-29 10:30",
        ]
    );
}

#[test]
fn it_opens_the_home() {
    let pushes = alarm(&mut in_lapse(), "2026-12-25 10:30");

    assert_eq!(pushes[0].message, Message::Comeback);
    assert_eq!(pushes[0].opens, Page::Home);
    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&pushes).unwrap(),
        r#"[{"message":"comeback","opens":"home"}]"#
    );
}

#[test]
fn a_day_that_is_skipped_or_freed_gets_none() {
    for action in [Skip, free("2026-12-25")] {
        let mut mavie = in_lapse();
        mavie.owner("2026-12-25 09:00", action.clone());

        let next = planned(&mut mavie, "2026-12-25 09:01");

        assert_eq!(next, "2026-12-26 10:30", "after {action:?}");
    }
}

#[test]
fn taking_that_back_in_time_brings_it_back() {
    let mut mavie = in_lapse();
    mavie.owner("2026-12-25 09:00", Skip);
    mavie.owner("2026-12-25 09:01", TakeBackSkip);
    mavie.owner("2026-12-25 09:02", CheckIn(Movement));
    mavie.owner("2026-12-25 09:03", UndoCheckIn(Movement));

    assert_eq!(planned(&mut mavie, "2026-12-25 09:04"), "2026-12-25 10:30");
}

#[test]
fn changing_a_day_changes_what_will_be_sent() {
    let mut mavie = in_lapse();
    mavie.owner("2026-12-24 20:00", free("2026-12-25"));
    assert_eq!(planned(&mut mavie, "2026-12-24 20:01"), "2026-12-26 10:30");

    mavie.owner("2026-12-24 20:02", move_to("2026-12-25", "19:00"));
    assert_eq!(planned(&mut mavie, "2026-12-24 20:03"), "2026-12-25 10:30");

    mavie.owner("2026-12-27 20:00", move_to("2026-12-28", "19:00"));
    assert_eq!(planned(&mut mavie, "2026-12-27 20:01"), "2026-12-28 10:30");
}

#[test]
fn after_half_past_ten_nothing_is_sent_at_once() {
    // A free day becomes a Movement Day.
    let mut mavie = in_lapse();
    planned(&mut mavie, "2026-12-27 20:00");
    let changed = mavie.owner("2026-12-28 15:00", move_to("2026-12-28", "19:00"));
    assert!(changed.pushes.is_empty());
    assert_eq!(next_comeback(&mavie, changed.next_wake), "2026-12-29 10:30");

    // A skip is taken back.
    let mut mavie = in_lapse();
    mavie.owner("2026-12-25 09:00", Skip);
    let taken_back = mavie.owner("2026-12-25 10:30", TakeBackSkip);
    assert_eq!(
        next_comeback(&mavie, taken_back.next_wake),
        "2026-12-26 10:30"
    );
}

#[test]
fn a_late_alarm_still_sends_it_until_the_first_nudge_comes() {
    let pushes = alarm(&mut in_lapse(), "2026-12-25 18:44");
    assert_eq!(pushes[0].useful_for, Duration::from_secs(60));

    assert!(alarm(&mut in_lapse(), "2026-12-25 18:45").is_empty());
}

#[test]
fn an_alarm_that_comes_only_in_the_silent_hours_waits_for_the_next_day() {
    let mut mavie = in_lapse();
    assert!(alarm(&mut mavie, "2026-12-26 09:00").is_empty());

    assert_eq!(planned(&mut mavie, "2026-12-26 09:01"), "2026-12-26 10:30");
}

#[test]
fn an_early_or_repeated_alarm_never_calls_twice() {
    let mut mavie = in_lapse();
    assert!(alarm(&mut mavie, "2026-12-25 10:29").is_empty());
    assert_eq!(mavie.event("2026-12-25 10:30", AlarmFired).pushes.len(), 1);

    let again = mavie.event("2026-12-25 10:30", AlarmFired);

    assert!(again.pushes.is_empty());
    assert_eq!(next_comeback(&mavie, again.next_wake), "2026-12-26 10:30");
}

#[test]
fn what_the_owner_does_before_a_late_alarm_still_counts() {
    for action in [Skip, free("2026-12-25")] {
        let mut mavie = in_lapse();
        planned(&mut mavie, "2026-12-24 20:00");

        let outcome = mavie.owner("2026-12-25 10:31", action.clone());
        let late = mavie.event("2026-12-25 10:32", AlarmFired);

        assert!(late.pushes.is_empty(), "after {action:?}");
        assert_eq!(next_comeback(&mavie, outcome.next_wake), "2026-12-26 10:30");
    }

    // Anything else leaves it to its alarm.
    let mut mavie = in_lapse();
    planned(&mut mavie, "2026-12-24 20:00");
    assert_eq!(planned(&mut mavie, "2026-12-25 10:31"), "2026-12-25 10:30");
    assert_eq!(mavie.event("2026-12-25 10:32", AlarmFired).pushes.len(), 1);
}

#[test]
fn it_follows_the_phone_to_another_time_zone() {
    let mut mavie = in_lapse();
    planned(&mut mavie, "2026-12-24 20:00");

    mavie.travel_to("Europe/Lisbon");

    // The same evening, three hours later by the clock there.
    assert_eq!(planned(&mut mavie, "2026-12-24 23:01"), "2026-12-25 10:30");
}

#[test]
fn a_day_that_starts_again_by_travelling_has_no_second_one() {
    let mut mavie = in_lapse();
    mavie.travel_to("Asia/Tokyo");
    planned(&mut mavie, "2026-12-25 09:00");
    assert_eq!(mavie.event("2026-12-25 10:30", AlarmFired).pushes.len(), 1);

    // Where it is still the evening before.
    mavie.travel_to(common::SAO_PAULO);

    assert_eq!(planned(&mut mavie, "2026-12-24 23:00"), "2026-12-26 10:30");
}

/// What still goes out on the 25th after these actions at 09:00.
fn left_on_the_25th(mavie: &mut Mavie, actions: &[Action]) -> Vec<(String, Message)> {
    let mut wake = None;
    for action in actions {
        let outcome = mavie.owner("2026-12-25 09:00", action.clone());
        assert!(outcome.pushes.is_empty());
        wake = outcome.next_wake;
    }
    let sent = mavie.alarms_until("2026-12-25 23:59", wake).into_iter();
    let about_movement = sent.filter(|(_, push)| !is_about_another_habit(push));
    about_movement
        .map(|(at, push)| (at[11..].to_owned(), push.message))
        .collect()
}

#[test]
fn whoever_told_about_a_later_gets_none() {
    for actions in [
        &[Later][..],
        &[Later, CheckIn(Movement), UndoCheckIn(Movement)],
    ] {
        let sent = left_on_the_25th(&mut in_lapse(), actions);

        assert!(
            !sent.iter().any(|(_, it)| *it == Message::Comeback),
            "{actions:?}"
        );
        // Those around the time stay.
        let nudges = sent.iter().filter(|(at, _)| at.as_str() >= "18:45");
        assert_eq!(nudges.count(), 4, "after {actions:?}: {sent:?}");
    }
}

#[test]
fn taking_that_back_brings_only_what_is_still_ahead() {
    let mut mavie = in_lapse();
    let actions = [Later, Skip, TakeBackSkip];
    let early = left_on_the_25th(&mut mavie.clone(), &actions);
    assert_eq!(early[0], ("10:30".to_owned(), Message::Comeback));

    mavie.owner("2026-12-25 10:29", Later);
    mavie.owner("2026-12-25 10:31", Skip);
    let late = mavie.owner("2026-12-25 10:32", TakeBackSkip);

    assert!(late.pushes.is_empty());
    assert_eq!(next_comeback(&mavie, late.next_wake), "2026-12-26 10:30");
}

#[test]
fn a_late_alarm_does_not_call_whoever_went_meanwhile() {
    let mut mavie = in_lapse();
    planned(&mut mavie, "2026-12-24 20:00");
    mavie.owner("2026-12-25 10:31", Later);

    let late = mavie.event("2026-12-25 10:32", AlarmFired);

    assert!(late.pushes.is_empty());
}
