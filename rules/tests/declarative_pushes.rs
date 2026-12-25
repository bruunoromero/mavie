//! Which pushes the phone shows by itself, and which need the app's service worker.

mod common;

use common::{Mavie, is_about_another_habit, pick, write_fuel};
use mavie_rules::{
    Action::{SendTest, SetOff, StartTestWeek},
    Event::AlarmFired,
    FROM_PUSH, Message,
    MovementSlot::Lunch,
    Page,
};

#[test]
fn a_push_of_a_test_week_is_not_declarative_because_the_phone_must_report_it() {
    let mut mavie = Mavie::new();
    let started = mavie.owner("2026-12-24 09:00", StartTestWeek);

    let mut sent = mavie.alarms_until("2026-12-24 23:59", started.next_wake);
    // Those about Water and Meals come on every day, and aren't part of the week.
    sent.retain(|(_, push)| !is_about_another_habit(push));

    assert!(sent.len() >= 5);
    for (at, push) in sent {
        assert!(push.test_push.is_some() && !push.is_declarative(), "{at}");
    }
}

#[test]
fn every_other_push_is_declarative_also_while_a_test_week_runs() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", StartTestWeek);
    mavie.owner("2026-12-24 09:00", write_fuel(1, "Subir a serra"));

    let mut sent = mavie.owner("2026-12-24 09:01", SendTest).pushes;
    sent.extend(mavie.event("2026-12-25 10:30", AlarmFired).pushes);
    mavie.owner("2026-12-25 11:00", pick(Lunch));
    for at in ["12:45", "12:55"] {
        sent.extend(mavie.event(&format!("2026-12-25 {at}"), AlarmFired).pushes);
    }
    mavie.owner("2026-12-25 12:56", SetOff);
    sent.extend(mavie.event("2026-12-25 13:06", AlarmFired).pushes);

    sent.retain(|push| push.test_push.is_none());
    let messages: Vec<_> = sent.iter().map(|push| push.message).collect();
    let expected = [
        Message::Test,
        Message::Question,
        Message::NudgeFirst,
        Message::NudgeBefore,
        Message::NudgeOnTheWay,
    ];
    assert_eq!(messages, expected);
    assert!(sent.iter().all(|push| push.is_declarative()));
    assert!(sent.iter().any(|push| push.note.is_some()));
}

#[test]
fn every_page_is_found_again_by_its_address() {
    for page in [
        Page::Home,
        Page::Notifications,
        Page::Fuel,
        Page::WriteFuel,
        Page::Times,
        Page::Meals,
    ] {
        assert_eq!(Page::at(page.path()), page);
        // The service worker makes the address from the name, which older ones keep doing.
        let name = serde_json::to_string(&page).unwrap();
        assert_eq!(Page::at(&format!("/{}", name.trim_matches('"'))), page);
    }
    assert_eq!(Page::at("/from_a_newer_build"), Page::Home);
}

#[test]
fn a_push_opens_its_page_with_a_sign_that_it_was_tapped() {
    let mut mavie = Mavie::new();
    let push = mavie.owner("2026-12-24 11:00", SendTest).pushes.remove(0);

    let address = push.address();

    assert_eq!(address, "/notifications?tapped");
    assert_eq!(address.strip_suffix(FROM_PUSH), Some(push.opens.path()));
}
