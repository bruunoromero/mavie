//! After two weeks without a check-in or any use of the app, the Weekly Message takes the place
//! of all others.

mod common;

use common::{Mavie, answer, set_day, write_fuel};
use mavie_rules::{
    Action::{self, CheckIn, MarkFuel, SendTest, StartTestWeek, StopTestWeek},
    Answer::Skip,
    DayKind::Office,
    Event::{AlarmFired, AppOpened, Owner, PhoneGone, PhoneSaved, TestPushReceived},
    FuelId,
    Habit::Movement,
    Message::{self, Weekly},
    Outcome, Page, Receipt,
    Situation::Comeback,
    SubscriptionFingerprint,
};
use std::time::Duration;

// The 24th of December is a Thursday, and so is the 7th of January, 14 days later. Thursdays are
// Office Days, and Fridays, Saturdays, Sundays and Tuesdays are Home Days.

const PHONE: SubscriptionFingerprint = SubscriptionFingerprint(1);
const WEEKLY: [&str; 3] = ["2027-01-08 10:30", "2027-01-15 10:30", "2027-01-22 10:30"];

fn opened(local_time: &str) -> (Mavie, Outcome) {
    let mut mavie = Mavie::new();
    mavie.event(local_time, PhoneSaved(PHONE));
    let outcome = mavie.event(local_time, AppOpened);
    (mavie, outcome)
}

/// Everything that goes out until then if nobody uses the app: when, what and with which note.
fn sent(mavie: &mut Mavie, after: &Outcome, until: &str) -> Vec<(String, Message, Option<String>)> {
    let sent = mavie.alarms_until(until, after.next_wake).into_iter();
    sent.map(|(at, push)| (at, push.message, push.note))
        .collect()
}

/// When the weekly ones go out, after checking that nothing else does once they began.
fn weekly(mavie: &mut Mavie, after: &Outcome, until: &str) -> Vec<String> {
    let sent = sent(mavie, after, until);
    let quiet = sent.iter().skip_while(|(_, message, _)| *message != Weekly);
    let quiet: Vec<_> = quiet.collect();
    assert!(
        quiet.iter().all(|(_, message, _)| *message == Weekly),
        "{quiet:?}"
    );
    quiet.into_iter().map(|(at, ..)| at.clone()).collect()
}

#[test]
fn after_two_weeks_only_one_message_a_week_goes_out() {
    let (mut mavie, open) = opened("2026-12-24 09:00");
    let all = sent(&mut mavie, &open, "2027-01-24 23:59");

    let last_other = all.iter().rfind(|(_, message, _)| *message != Weekly);
    assert_eq!(last_other.unwrap().0, "2027-01-05 19:15");
    let quiet = all.iter().filter(|(_, message, _)| *message == Weekly);
    assert_eq!(quiet.map(|(at, ..)| at).collect::<Vec<_>>(), WEEKLY);
}

#[test]
fn it_begins_with_the_first_home_day_from_the_14th_day_on() {
    for (used, first) in [
        ("2026-12-25", "2027-01-08 10:30"),
        ("2026-12-26", "2027-01-09 10:30"),
        ("2026-12-28", "2027-01-12 10:30"),
    ] {
        let (mut mavie, open) = opened(&format!("{used} 09:00"));
        assert_eq!(weekly(&mut mavie, &open, first), [first], "after {used}");
    }
    // The day ends at 04:00.
    let (mut mavie, open) = opened("2026-12-26 03:00");
    assert_eq!(weekly(&mut mavie, &open, WEEKLY[0]), WEEKLY[..1]);
}

#[test]
fn it_opens_the_home_is_declarative_and_never_comes_in_the_silent_hours() {
    let (mut mavie, open) = opened("2026-12-24 09:00");
    let pushes = mavie.alarms_until(WEEKLY[0], open.next_wake);
    let push = &pushes.last().unwrap().1;

    assert_eq!((push.message, push.opens), (Weekly, Page::Home));
    assert!(push.is_declarative());
    assert_eq!(
        serde_json::to_string(push).unwrap(),
        r#"{"message":"weekly","opens":"home"}"#
    );
    // Until midnight.
    assert_eq!(push.useful_for, Duration::from_secs((13 * 60 + 30) * 60));
}

#[test]
fn a_late_alarm_sends_it_once_and_waits_for_the_end_of_the_silent_hours() {
    let (mut mavie, open) = opened("2026-12-24 09:00");
    mavie.alarms_until("2027-01-07 23:59", open.next_wake);

    let late = mavie.event("2027-01-09 02:00", AlarmFired);
    assert!(late.pushes.is_empty());
    assert_eq!(mavie.local(late.next_wake), "2027-01-09 10:30");
    let late = mavie.event("2027-01-09 15:00", AlarmFired);
    assert_eq!(late.pushes[0].message, Weekly);
    assert!(
        mavie
            .event("2027-01-09 15:00", AlarmFired)
            .pushes
            .is_empty()
    );

    assert_eq!(mavie.local(late.next_wake), "2027-01-16 10:30");
}

#[test]
fn any_use_of_the_app_puts_it_off() {
    let of_the_owner: [Action; 5] = [
        CheckIn(Movement),
        answer(Skip),
        SendTest,
        write_fuel(1, "Serra"),
        set_day("2026-12-28", Office),
    ];
    let uses = of_the_owner.map(Owner).into_iter().chain([AppOpened]);
    for event in uses {
        let (mut mavie, _) = opened("2026-12-24 09:00");
        let used = mavie.event("2026-12-26 09:00", event.clone());

        let weekly = weekly(&mut mavie, &used, WEEKLY[1]);
        assert_eq!(weekly, ["2027-01-09 10:30"], "after {event:?}");
    }
}

#[test]
fn what_the_app_or_the_phone_does_by_itself_is_no_use() {
    let receipt = Receipt {
        number: 1,
        arrived_ms_ago: 0,
    };
    for event in [
        PhoneSaved(PHONE),
        PhoneSaved(SubscriptionFingerprint(2)),
        PhoneGone(PHONE),
        TestPushReceived(receipt),
        AlarmFired,
    ] {
        let (mut mavie, _) = opened("2026-12-24 09:00");
        let later = mavie.event("2027-01-04 09:00", event.clone());

        let weekly = weekly(&mut mavie, &later, WEEKLY[0]);
        assert_eq!(weekly, WEEKLY[..1], "after {event:?}");
    }
}

#[test]
fn the_first_event_of_a_new_version_starts_the_count() {
    // What the version before stored, with a check-in long ago.
    let older =
        r#"{"remembers_since":"2026-11-01","check_ins":[{"habit":"movement","day":"2026-11-01"}]}"#;
    let mut mavie = Mavie::stored(older);

    let first = mavie.event("2026-12-24 09:00", AlarmFired);

    let all = sent(&mut mavie, &first, "2027-01-08 23:59");
    assert_eq!(all[0].0, "2026-12-25 10:30");
    assert_eq!(all[0].1, Message::Comeback);
    let quiet: Vec<_> = all.iter().filter(|it| it.1 == Weekly).collect();
    assert_eq!(quiet.len(), 1);
    assert_eq!(quiet[0].0, WEEKLY[0]);
}

#[test]
fn using_the_app_again_brings_the_others_back_at_once() {
    let nudges = ["18:45", "18:55", "19:05", "19:15"];
    for (back, expected) in [
        ("09:00", vec!["10:30", "18:45", "18:55", "19:05", "19:15"]),
        // The weekly one went out that day, and the question doesn't follow it.
        ("11:00", nudges.to_vec()),
        ("18:50", nudges[1..].to_vec()),
    ] {
        let (mut mavie, open) = opened("2026-12-24 09:00");
        let back = format!("2027-01-08 {back}");
        mavie.alarms_until(&back, open.next_wake);

        let opened = mavie.event(&back, AppOpened);

        assert!(opened.pushes.is_empty());
        let all = sent(&mut mavie, &opened, "2027-01-08 23:59");
        let times: Vec<_> = all.iter().map(|(at, ..)| &at[11..]).collect();
        assert_eq!(times, expected, "back at {back}");
        assert!(all.iter().all(|(_, message, _)| *message != Weekly));
        // And the next two weeks are like any.
        let next = mavie.event("2027-01-09 09:00", AlarmFired);
        let next = sent(&mut mavie, &next, "2027-01-09 10:30");
        assert_eq!(next[0].1, Message::Comeback);
    }
}

#[test]
fn a_second_absence_is_like_the_first() {
    let (mut mavie, open) = opened("2026-12-24 09:00");
    mavie.alarms_until(WEEKLY[0], open.next_wake);
    let back = mavie.event("2027-01-08 12:00", AppOpened);

    let again = weekly(&mut mavie, &back, "2027-01-29 23:59");

    assert_eq!(again, ["2027-01-22 10:30", "2027-01-29 10:30"]);
}

#[test]
fn opening_the_app_again_the_same_day_changes_nothing_stored() {
    // Only then can the backend do without writing.
    for (first, again) in [("09:00", "09:05"), ("10:40", "18:00"), ("19:20", "23:00")] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-24 09:00", write_fuel(1, "Serra"));
        mavie.owner("2026-12-24 09:00", StartTestWeek);
        mavie.owner("2026-12-24 09:01", StopTestWeek);
        let open = |mavie: &mut Mavie, at: &str| {
            let opened = mavie.event(&format!("2027-01-01 {at}"), AppOpened);
            serde_json::to_string(&opened.state).unwrap()
        };
        assert_eq!(open(&mut mavie, first), open(&mut mavie, again), "{first}");
    }
}

/// These notes, all strong but the last.
fn with_notes(texts: &[&str]) -> (Mavie, Outcome) {
    let (mut mavie, mut last) = opened("2026-12-24 09:00");
    for (id, text) in (1..).zip(texts) {
        mavie.owner("2026-12-24 09:00", write_fuel(id, text));
        let strong = (id as usize) < texts.len();
        let id = FuelId(id);
        last = mavie.owner("2026-12-24 09:00", MarkFuel { id, strong });
    }
    (mavie, last)
}

#[test]
fn it_carries_another_strong_note_each_week_the_one_that_the_home_shows() {
    let (mut mavie, open) = with_notes(&["Serra", "Praia", "Rir alto", "Dormir bem"]);
    let mut wake = open.next_wake;
    let mut carried = Vec::new();
    for at in WEEKLY {
        let before = mavie.alarms_until(&at.replace("10:30", "10:29"), wake);
        assert!(carried.is_empty() || before.is_empty());
        // An app left open loads again unseen, and saves its subscription.
        let night = at.replace("10:30", "05:00");
        mavie.event(&night, PhoneSaved(PHONE));
        let seen_before = home_note(&mavie, &night);

        let outcome = mavie.event(at, AlarmFired);

        wake = outcome.next_wake;
        let note = outcome.pushes[0].note.clone();
        assert_eq!(note, home_note(&mavie, at));
        assert_eq!(note, seen_before);
        carried.push(note.unwrap());
        // On a day on which nothing goes out, no note has its turn.
        mavie.event(&next_day(at), PhoneSaved(PHONE));
    }
    assert_eq!(carried, ["Rir alto", "Serra", "Praia"]);

    // Whoever opens it later that day finds the same.
    let note = home_note(&mavie, "2027-01-22 12:00");
    mavie.event("2027-01-22 15:00", AppOpened);
    assert_eq!(home_note(&mavie, "2027-01-22 15:00"), note);
}

/// The day after one of `WEEKLY`, which is a Home Day too.
fn next_day(weekly: &str) -> String {
    let day: jiff::civil::Date = weekly[..10].parse().unwrap();
    format!("{} 09:00", day.tomorrow().unwrap())
}

fn home_note(mavie: &Mavie, local_time: &str) -> Option<String> {
    let now = mavie.now(local_time);
    let screen = mavie.screen(local_time);
    assert_eq!(screen.situation(&now), Comeback);
    screen.comeback_note(&now).map(str::to_owned)
}
