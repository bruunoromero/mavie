//! The question comes as a push at 10:30 on Home Days that have no answer yet.

mod common;

use common::{Mavie, answer, is_apart_from_movement, pick, set_day};
use jiff::Timestamp;
use mavie_rules::{
    Action::{
        self, CheckIn, EndMeeting, InMeeting, Rest, SetOff, ShrinkTo, TakeBackSkip, UndoCheckIn,
    },
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, PhoneSaved},
    Habit::Movement,
    Message,
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Page, Push, SubscriptionFingerprint,
    TinyVersion::AtHome,
};
use std::time::Duration;

// The 24th is a Thursday, an Office Day. The next three are Home Days, and then come a Monday,
// which isn't one, and a Tuesday, which is.

const PHONE: SubscriptionFingerprint = SubscriptionFingerprint(1);

/// Opens the app, and tells for when the next question is planned.
fn planned(mavie: &mut Mavie, local_time: &str) -> String {
    let wake = mavie.event(local_time, PhoneSaved(PHONE)).next_wake;
    next_question(mavie, wake)
}

/// When the next question goes out if every alarm from `wake` on is on time and nothing else
/// happens. Nudges can come before it.
fn next_question(mavie: &Mavie, wake: Option<Timestamp>) -> String {
    questions(mavie, wake).swap_remove(0)
}

fn questions(mavie: &Mavie, wake: Option<Timestamp>) -> Vec<String> {
    let sent = mavie.clone().alarms_until("2027-01-04 12:00", wake);
    let questions = sent.into_iter().filter(|(_, push)| is_question(push));
    questions.map(|(at, _)| at).collect()
}

/// Also when a Comeback takes its place, because it goes by the same rules.
fn is_question(push: &Push) -> bool {
    is_morning(push.message)
}

fn is_morning(message: Message) -> bool {
    matches!(message, Message::Question | Message::Comeback)
}

/// Opens the app on the evening before the 25th, and then lets an alarm fire. Tells what it
/// asked.
fn alarm(mavie: &mut Mavie, local_time: &str) -> Vec<Push> {
    assert_eq!(planned(mavie, "2026-12-24 20:00"), "2026-12-25 10:30");
    let pushes = mavie.event(local_time, AlarmFired).pushes;
    pushes.into_iter().filter(is_question).collect()
}

#[test]
fn it_goes_out_at_half_past_ten_on_home_days_only() {
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 09:00", PhoneSaved(PHONE));

    assert_eq!(
        questions(&mavie, opened.next_wake),
        [
            "2026-12-25 10:30",
            "2026-12-26 10:30",
            "2026-12-27 10:30",
            "2026-12-29 10:30",
            "2027-01-01 10:30",
            "2027-01-02 10:30",
            "2027-01-03 10:30",
        ]
    );
}

#[test]
fn it_opens_the_home_and_belongs_to_no_test_week() {
    let pushes = alarm(&mut Mavie::new(), "2026-12-25 10:30");

    assert_eq!(pushes[0].message, Message::Question);
    assert_eq!(pushes[0].opens, Page::Home);
    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&pushes).unwrap(),
        r#"[{"message":"question","opens":"home"}]"#
    );
}

#[test]
fn a_day_with_an_answer_or_a_check_in_gets_none() {
    for action in [pick(Lunch), answer(Skip), CheckIn(Movement)] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", action.clone());

        let next = planned(&mut mavie, "2026-12-25 09:01");

        assert_eq!(next, "2026-12-26 10:30", "after {action:?}");
    }
}

#[test]
fn taking_that_back_in_time_brings_it_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", answer(Skip));
    mavie.owner("2026-12-25 09:01", TakeBackSkip);
    mavie.owner("2026-12-25 09:02", CheckIn(Movement));
    mavie.owner("2026-12-25 09:03", UndoCheckIn(Movement));

    assert_eq!(planned(&mut mavie, "2026-12-25 09:04"), "2026-12-25 10:30");
}

#[test]
fn flipping_a_day_changes_what_will_be_sent() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 20:00", set_day("2026-12-25", Office));
    assert_eq!(planned(&mut mavie, "2026-12-24 20:01"), "2026-12-26 10:30");

    mavie.owner("2026-12-24 20:02", set_day("2026-12-25", Home));
    assert_eq!(planned(&mut mavie, "2026-12-24 20:03"), "2026-12-25 10:30");

    mavie.owner("2026-12-27 20:00", set_day("2026-12-28", Home));
    assert_eq!(planned(&mut mavie, "2026-12-27 20:01"), "2026-12-28 10:30");
}

#[test]
fn a_week_of_nothing_but_office_days_only_puts_it_off() {
    let mut mavie = Mavie::new();
    for day in 24..=30 {
        let day = format!("2026-12-{day}");
        mavie.owner("2026-12-24 09:00", set_day(&day, Office));
    }

    assert_eq!(planned(&mut mavie, "2026-12-24 09:01"), "2027-01-01 10:30");
}

#[test]
fn after_half_past_ten_nothing_is_sent_at_once() {
    // A new version starts in the middle of a Home Day.
    let mut mavie = Mavie::stored(r#"{"check_ins":[]}"#);
    let first = mavie.event("2026-12-25 15:00", AlarmFired);
    assert!(first.pushes.is_empty());
    assert_eq!(next_question(&mavie, first.next_wake), "2026-12-26 10:30");

    // An Office Day becomes a Home Day.
    let mut mavie = Mavie::new();
    let flipped = mavie.owner("2026-12-28 15:00", set_day("2026-12-28", Home));
    assert!(flipped.pushes.is_empty());
    assert_eq!(next_question(&mavie, flipped.next_wake), "2026-12-29 10:30");

    // A skip is taken back.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", answer(Skip));
    let taken_back = mavie.owner("2026-12-25 10:30", TakeBackSkip);
    assert_eq!(
        next_question(&mavie, taken_back.next_wake),
        "2026-12-26 10:30"
    );
}

#[test]
fn it_is_useful_until_the_slot_that_stands_without_an_answer() {
    let hours = |hours: f64| Duration::from_secs_f64(hours * 3600.0);

    let pushes = alarm(&mut Mavie::new(), "2026-12-25 10:30");
    assert_eq!(pushes[0].useful_for, hours(8.25));

    let mut early = Mavie::new();
    early.owner("2026-12-22 09:00", pick(BeforeWork));
    let pushes = alarm(&mut early, "2026-12-25 10:30");
    assert_eq!(pushes[0].useful_for, hours(0.25));
}

#[test]
fn a_late_alarm_still_sends_it_until_that_launch_sequence_begins() {
    let pushes = alarm(&mut Mavie::new(), "2026-12-25 18:44");
    assert_eq!(pushes[0].useful_for, Duration::from_secs(60));

    assert!(alarm(&mut Mavie::new(), "2026-12-25 18:45").is_empty());

    let mut early = Mavie::new();
    early.owner("2026-12-22 09:00", pick(BeforeWork));
    assert!(alarm(&mut early, "2026-12-25 10:45").is_empty());
}

#[test]
fn an_alarm_that_comes_only_in_the_silent_hours_waits_for_the_next_day() {
    let mut mavie = Mavie::new();
    assert!(alarm(&mut mavie, "2026-12-26 09:00").is_empty());

    assert_eq!(planned(&mut mavie, "2026-12-26 09:01"), "2026-12-26 10:30");
}

#[test]
fn an_early_or_repeated_alarm_never_asks_twice() {
    let mut mavie = Mavie::new();
    assert!(alarm(&mut mavie, "2026-12-25 10:29").is_empty());
    assert_eq!(mavie.event("2026-12-25 10:30", AlarmFired).pushes.len(), 1);

    let again = mavie.event("2026-12-25 10:30", AlarmFired);

    assert!(again.pushes.is_empty());
    assert_eq!(next_question(&mavie, again.next_wake), "2026-12-26 10:30");
}

#[test]
fn what_the_owner_does_before_a_late_alarm_still_counts() {
    for action in [
        pick(AfterWork),
        answer(Skip),
        CheckIn(Movement),
        set_day("2026-12-25", Office),
    ] {
        let mut mavie = Mavie::new();
        planned(&mut mavie, "2026-12-24 20:00");

        let outcome = mavie.owner("2026-12-25 10:31", action.clone());
        let late = mavie.event("2026-12-25 10:32", AlarmFired);

        assert!(late.pushes.is_empty(), "after {action:?}");
        assert_eq!(next_question(&mavie, outcome.next_wake), "2026-12-26 10:30");
    }

    // Anything else leaves it to its alarm.
    let mut mavie = Mavie::new();
    planned(&mut mavie, "2026-12-24 20:00");
    assert_eq!(planned(&mut mavie, "2026-12-25 10:31"), "2026-12-25 10:30");
    assert_eq!(mavie.event("2026-12-25 10:32", AlarmFired).pushes.len(), 1);
}

#[test]
fn it_follows_the_phone_to_another_time_zone() {
    let mut mavie = Mavie::new();
    planned(&mut mavie, "2026-12-24 20:00");

    mavie.travel_to("Europe/Lisbon");

    // The same evening, three hours later by the clock there.
    assert_eq!(planned(&mut mavie, "2026-12-24 23:01"), "2026-12-25 10:30");
}

#[test]
fn a_day_that_starts_again_by_travelling_has_no_second_question() {
    let mut mavie = Mavie::new();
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
    let about_movement = sent.filter(|(_, push)| !is_apart_from_movement(push));
    about_movement
        .map(|(at, push)| (at[11..].to_owned(), push.message))
        .collect()
}

#[test]
fn whoever_already_goes_or_told_about_a_meeting_is_not_asked() {
    for actions in [
        &[SetOff][..],
        &[ShrinkTo(AtHome)],
        &[InMeeting],
        &[InMeeting, EndMeeting],
        &[SetOff, InMeeting],
        // Back at their step, as before.
        &[SetOff, Rest, TakeBackSkip],
        &[SetOff, CheckIn(Movement), UndoCheckIn(Movement)],
    ] {
        for in_lapse in [false, true] {
            let mut mavie = Mavie::new();
            if in_lapse {
                mavie.event("2026-12-18 09:00", AlarmFired);
            }

            let sent = left_on_the_25th(&mut mavie, actions);

            assert!(!sent.iter().any(|(_, it)| is_morning(*it)), "{actions:?}");
            // Those around the slot stay.
            let nudges = sent.iter().filter(|(at, _)| at.as_str() >= "18:45");
            assert_eq!(nudges.count(), 4, "after {actions:?}: {sent:?}");
        }
    }
}

#[test]
fn taking_that_back_brings_only_what_is_still_ahead() {
    let mut mavie = Mavie::new();
    let actions = [SetOff, answer(Skip), TakeBackSkip];
    let early = left_on_the_25th(&mut mavie.clone(), &actions);
    assert_eq!(early[0], ("10:30".to_owned(), Message::Question));

    mavie.owner("2026-12-25 10:29", SetOff);
    mavie.owner("2026-12-25 10:31", answer(Skip));
    let late = mavie.owner("2026-12-25 10:32", TakeBackSkip);

    assert!(late.pushes.is_empty());
    assert_eq!(next_question(&mavie, late.next_wake), "2026-12-26 10:30");
}

#[test]
fn a_late_alarm_does_not_ask_whoever_went_meanwhile() {
    for action in [SetOff, ShrinkTo(AtHome), InMeeting] {
        let mut mavie = Mavie::new();
        planned(&mut mavie, "2026-12-24 20:00");
        mavie.owner("2026-12-25 10:31", action.clone());

        let late = mavie.event("2026-12-25 10:32", AlarmFired);

        assert!(late.pushes.is_empty(), "after {action:?}");
    }
}
