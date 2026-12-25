//! Around the Movement Slot of a Home Day, Mavie calls up to four times, until the owner
//! responds.

mod common;

use common::{Mavie, SAO_PAULO, answer, pick, set_day};
use jiff::civil::time;
use mavie_rules::{
    Action::{self, CheckIn, Rest, SetOff, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, PhoneGone, PhoneSaved},
    Habit::Movement,
    Message::{self, NudgeAfter, NudgeBefore, NudgeFirst, NudgeLast, NudgeOnTheWay},
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Outcome, Page, PushTrouble, Screen, SubscriptionFingerprint,
};
use std::time::Duration;

// The 24th is a Thursday, an Office Day. The next three are Home Days, and then comes a Monday,
// an Office Day.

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

/// Mavie after the owner picked lunch that Friday, and what an alarm at that time sends.
fn lunch_alarm(at: &str) -> (Mavie, Vec<(Message, Duration)>) {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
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
fn they_come_from_a_quarter_of_an_hour_before_the_slot_and_then_stop() {
    for (slot, times) in [
        (BeforeWork, ["10:45", "10:55", "11:05", "11:15"]),
        (Lunch, ["12:45", "12:55", "13:05", "13:15"]),
        (AfterWork, ["18:45", "18:55", "19:05", "19:15"]),
    ] {
        assert_eq!(times_after(&mut Mavie::new(), "09:00", pick(slot)), times);
    }
    let settings = Mavie::new().screen("2026-12-25 09:00").settings;
    assert_eq!(settings.nudged_from(Lunch), time(12, 45, 0, 0));
}

#[test]
fn each_one_says_where_the_day_is_and_only_the_first_is_about_the_work() {
    let mut mavie = Mavie::new();
    let picked = mavie.owner("2026-12-25 09:00", pick(Lunch));

    let messages: Vec<_> = series(&mut mavie, picked, "2026-12-25")
        .into_iter()
        .map(|(_, message)| message)
        .collect();

    assert_eq!(messages, [NudgeFirst, NudgeBefore, NudgeAfter, NudgeLast]);
}

#[test]
fn they_open_the_home() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));

    let pushes = mavie.event("2026-12-25 12:45", AlarmFired).pushes;

    assert_eq!(pushes[0].opens, Page::Home);
    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&pushes).unwrap(),
        r#"[{"message":"nudge_first","opens":"home"}]"#
    );
}

#[test]
fn a_day_without_an_answer_gets_them_for_the_slot_that_stands() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", pick(Lunch));

    // Nobody touches the app after that evening.
    let left = mavie.event("2026-12-24 20:00", PhoneSaved(PHONE));

    assert_eq!(
        series(&mut mavie, left, "2026-12-25"),
        [
            ("12:45".to_owned(), NudgeFirst),
            ("12:55".to_owned(), NudgeBefore),
            ("13:05".to_owned(), NudgeAfter),
            ("13:15".to_owned(), NudgeLast),
        ]
    );
}

#[test]
fn an_office_day_and_a_day_without_a_slot_get_none() {
    let mut mavie = Mavie::new();
    let office = set_day("2026-12-25", Office);
    assert!(times_after(&mut mavie, "09:00", office).is_empty());

    // It became a Home Day after the last slot.
    let mut mavie = Mavie::new();
    let flipped = mavie.owner("2026-12-28 19:00", set_day("2026-12-28", Home));
    assert!(series(&mut mavie, flipped, "2026-12-28").is_empty());
}

#[test]
fn a_response_ends_them() {
    for response in [
        CheckIn(Movement),
        answer(Skip),
        Rest,
        set_day("2026-12-25", Office),
    ] {
        let (mut mavie, first) = lunch_alarm("12:45");
        assert_eq!(first.len(), 1);

        let rest = times_after(&mut mavie, "12:50", response.clone());

        assert!(rest.is_empty(), "after {response:?}");
    }
}

#[test]
fn a_response_before_a_late_alarm_still_counts() {
    for response in [CheckIn(Movement), answer(Skip), Rest, pick(AfterWork)] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", pick(Lunch));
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

    let (mut mavie, _) = lunch_alarm("12:45");
    assert!(times_after(&mut mavie, "12:50", Rest).is_empty());
    let better = times_after(&mut mavie, "13:00", TakeBackSkip);
    assert_eq!(better, ["13:05", "13:15"]);

    // On the way they are apart from when the owner set off, not from when they felt better.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 12:50", pick(Lunch));
    mavie.owner("2026-12-25 12:50", SetOff);
    assert!(times_after(&mut mavie, "12:52", Rest).is_empty());
    let better = times_after(&mut mavie, "13:05", TakeBackSkip);
    assert_eq!(better, ["13:10", "13:20"]);

    // The day goes by the Usual Slot again.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", answer(Skip));
    let taken_back = times_after(&mut mavie, "18:50", TakeBackSkip);
    assert_eq!(taken_back, ["18:55", "19:05", "19:15"]);
}

#[test]
fn another_slot_starts_a_series_of_its_own() {
    // Before the first nudge, in the middle, and after the last one.
    for at in ["10:00", "12:50", "13:40"] {
        let mut mavie = Mavie::new();
        let picked = mavie.owner("2026-12-25 09:00", pick(Lunch));
        mavie.alarms_until(&format!("2026-12-25 {at}"), picked.next_wake);

        let times = times_after(&mut mavie, at, pick(AfterWork));

        assert_eq!(times, ["18:45", "18:55", "19:05", "19:15"], "at {at}");
    }
}

#[test]
fn only_one_nudge_a_day_is_the_first() {
    let (mut mavie, _) = lunch_alarm("12:45");
    let changed = mavie.owner("2026-12-25 12:50", pick(AfterWork));

    let sent = series(&mut mavie, changed, "2026-12-25");

    assert_eq!(sent[0], ("18:45".to_owned(), NudgeBefore));
}

#[test]
fn picking_a_slot_again_repeats_nothing() {
    let (mut mavie, _) = lunch_alarm("12:45");
    let same = times_after(&mut mavie.clone(), "12:46", pick(Lunch));
    assert_eq!(same, ["12:55", "13:05", "13:15"]);

    mavie.owner("2026-12-25 12:46", pick(AfterWork));
    let back = times_after(&mut mavie, "12:47", pick(Lunch));
    assert_eq!(back, ["12:55", "13:05", "13:15"]);

    // Not even one that waits for its late alarm is sent by the tap itself.
    let mut late = Mavie::new();
    late.owner("2026-12-25 09:00", pick(Lunch));
    assert!(
        late.owner("2026-12-25 12:46", pick(Lunch))
            .pushes
            .is_empty()
    );
    assert_eq!(alarm(&mut late, "12:47"), [(NudgeFirst, minutes(8))]);
}

#[test]
fn a_slot_picked_late_misses_what_is_past() {
    let soon = times_after(&mut Mavie::new(), "12:50", pick(Lunch));
    assert_eq!(soon, ["12:55", "13:05", "13:15"]);

    // Tapped a moment before it started, and saved a moment after.
    let mut mavie = Mavie::new();
    let picked = mavie.owner("2026-12-25 13:00:01", pick(Lunch));
    let sent = series(&mut mavie, picked, "2026-12-25");
    // "In a bit" would no longer be true.
    assert_eq!(
        sent,
        [
            ("13:05".to_owned(), NudgeAfter),
            ("13:15".to_owned(), NudgeLast)
        ]
    );
}

#[test]
fn a_new_version_sends_nothing_at_once() {
    let older = r#"{"check_ins":[],"answers":{"2026-12-25":{"slot":"lunch"}}}"#;
    let mut mavie = Mavie::stored(older);

    let first = mavie.event("2026-12-25 12:50", AlarmFired);

    let sent = series(&mut mavie, first, "2026-12-25");
    assert_eq!(sent[0], ("12:55".to_owned(), NudgeFirst));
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
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.event("2026-12-25 12:56", PhoneSaved(PHONE));
    assert_eq!(alarm(&mut mavie, "12:57"), [(NudgeFirst, minutes(8))]);
}

#[test]
fn an_alarm_that_comes_only_in_the_silent_hours_sends_nothing() {
    for slot in [BeforeWork, Lunch, AfterWork] {
        for at in ["00:00", "03:59", "04:00", "10:29"] {
            let mut mavie = Mavie::new();
            mavie.owner("2026-12-25 09:00", pick(slot));

            let late = mavie.event(&format!("2026-12-26 {at}"), AlarmFired);

            assert!(late.pushes.is_empty(), "at {at}");
            // Nor is one put off: the next push is the next day's question.
            assert_eq!(mavie.local(late.next_wake), "2026-12-26 10:30");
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

    // A day that starts again after all of it. Its question was asked too, and nobody opens
    // the app again.
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    let there = mavie.owner("2026-12-25 09:00", pick(Lunch));
    assert_eq!(series(&mut mavie, there, "2026-12-25").len(), 4);
    mavie.travel_to(SAO_PAULO);
    let back = mavie.event("2026-12-25 02:00", PhoneSaved(PHONE));
    assert!(series(&mut mavie, back, "2026-12-25").is_empty());
}

#[test]
fn travelling_brings_back_neither_one_that_was_missed_nor_the_day_before() {
    // The slot was picked too late for the first one.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 12:50", pick(Lunch));
    assert_eq!(alarm(&mut mavie, "12:55").len(), 1);
    mavie.travel_to("America/Manaus");
    let moved = mavie.event("2026-12-25 11:56", PhoneSaved(PHONE));
    let rest = series(&mut mavie, moved, "2026-12-25");
    assert_eq!(rest[0], ("13:05".to_owned(), NudgeAfter));

    // Across the date line, a whole day back.
    let mut mavie = Mavie::new();
    mavie.travel_to("Pacific/Kiritimati");
    let there = mavie.owner("2026-12-25 09:00", pick(Lunch));
    assert_eq!(series(&mut mavie, there, "2026-12-25").len(), 4);
    mavie.owner("2026-12-26 09:00", pick(BeforeWork));
    let next_day = mavie.event("2026-12-26 10:45", AlarmFired);
    assert_eq!(next_day.pushes.len(), 1);
    mavie.travel_to("Pacific/Honolulu");
    let back = mavie.event("2026-12-25 10:46", PhoneSaved(PHONE));
    assert!(series(&mut mavie, back, "2026-12-25").is_empty());
}

#[test]
fn an_alarm_that_comes_only_the_next_day_starts_that_day_afresh() {
    let (mut mavie, _) = lunch_alarm("09:01");

    let late = mavie.event("2026-12-26 12:46", AlarmFired);

    // Its first nudge was never planned.
    assert!(late.pushes.is_empty());
    assert_eq!(mavie.local(late.next_wake), "2026-12-26 12:55");
}

#[test]
fn a_day_whose_question_was_asked_elsewhere_still_gets_them() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    mavie.event("2026-12-25 09:00", PhoneSaved(PHONE));
    assert_eq!(mavie.event("2026-12-25 10:30", AlarmFired).pushes.len(), 1);

    // Where it is still the evening before, and nobody opens the app again.
    mavie.travel_to(SAO_PAULO);
    let back = mavie.event("2026-12-24 23:00", PhoneSaved(PHONE));

    assert_eq!(series(&mut mavie, back, "2026-12-25").len(), 4);
}

#[test]
fn on_the_way_they_wait_ten_minutes_and_ask_about_arriving() {
    for (set_off, times) in [
        // Hours before the slot, they keep their times.
        ("15:00", vec!["18:45", "18:55", "19:05", "19:15"]),
        ("18:40", vec!["18:50", "19:00", "19:10", "19:20"]),
        ("18:50", vec!["19:00", "19:10", "19:20"]),
        ("19:02", vec!["19:12", "19:22"]),
        ("19:15", vec![]),
    ] {
        let mut mavie = Mavie::new();
        let picked = mavie.owner("2026-12-25 09:00", pick(AfterWork));
        mavie.alarms_until(&format!("2026-12-25 {set_off}"), picked.next_wake);

        let left = mavie.owner(&format!("2026-12-25 {set_off}"), SetOff);

        let sent = series(&mut mavie, left, "2026-12-25");
        let expected: Vec<_> = times
            .into_iter()
            .map(|at| (at.to_owned(), NudgeOnTheWay))
            .collect();
        assert_eq!(sent, expected, "set off at {set_off}");
    }
}

#[test]
fn one_that_was_due_when_the_owner_set_off_is_dropped() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.owner("2026-12-25 12:46", SetOff);

    assert!(alarm(&mut mavie, "12:47").is_empty());

    // A repeated tap doesn't put the next one off.
    let again = times_after(&mut mavie, "12:50", SetOff);
    assert_eq!(again, ["12:56", "13:06", "13:16"]);
}

#[test]
fn only_a_response_or_another_slot_ends_those_on_the_way() {
    let set_off = || {
        let mut mavie = lunch_alarm("12:45").0;
        mavie.owner("2026-12-25 12:50", SetOff);
        mavie
    };
    for response in [CheckIn(Movement), answer(Skip)] {
        assert!(times_after(&mut set_off(), "12:52", response).is_empty());
    }

    let mut mavie = set_off();
    let changed = mavie.owner("2026-12-25 12:52", pick(AfterWork));
    let sent = series(&mut mavie, changed, "2026-12-25");
    assert_eq!(sent[0], ("18:45".to_owned(), NudgeBefore));

    // Undoing the check-in leads back to the way there.
    let mut mavie = set_off();
    mavie.owner("2026-12-25 12:58", CheckIn(Movement));
    let undone = mavie.owner("2026-12-25 13:01", UndoCheckIn(Movement));
    let sent = series(&mut mavie, undone, "2026-12-25");
    assert_eq!(
        sent,
        [
            ("13:10".to_owned(), NudgeOnTheWay),
            ("13:20".to_owned(), NudgeOnTheWay)
        ]
    );
}

/// Whether the home may say that Mavie will call.
fn promises(screen: &Screen, mavie: &Mavie, at: &str) -> bool {
    screen.promises_nudge(None, &mavie.now(&format!("2026-12-25 {at}")))
}

#[test]
fn mavie_promises_to_call_only_until_the_first_step() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-25 08:00", PhoneSaved(PHONE));
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    // A screen that is kept knows it too.
    let kept = mavie.screen("2026-12-25 09:00");
    for (at, expected) in [("09:00", true), ("12:44", true), ("12:45", false)] {
        assert_eq!(promises(&kept, &mavie, at), expected, "at {at}");
        let fresh = mavie.screen(&format!("2026-12-25 {at}"));
        assert_eq!(promises(&fresh, &mavie, at), expected, "at {at}");
    }

    // The question promises nothing, even if a slot stands without an answer.
    mavie.owner("2026-12-25 09:01", answer(Skip));
    mavie.owner("2026-12-25 09:01", TakeBackSkip);
    let asked = mavie.screen("2026-12-25 09:01");
    assert!(!promises(&asked, &mavie, "09:01"));

    mavie.owner("2026-12-25 09:01", CheckIn(Movement));
    let started = mavie.screen("2026-12-25 09:01");
    assert!(!promises(&started, &mavie, "09:01"));
}

#[test]
fn mavie_promises_nothing_that_no_phone_would_get() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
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

#[test]
fn the_screen_of_an_older_backend_promises_nothing() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-25 08:00", PhoneSaved(PHONE));
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    assert!(promises(&mavie.screen("2026-12-25 09:00"), &mavie, "09:00"));
    let mut older = serde_json::to_value(mavie.screen("2026-12-25 09:00")).unwrap();
    older.as_object_mut().unwrap().remove("last_nudge").unwrap();
    let older: Screen = serde_json::from_value(older).unwrap();

    assert!(!promises(&older, &mavie, "09:00"));
}
