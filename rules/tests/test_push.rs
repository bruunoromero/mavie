//! The owner sends themselves a push, to see that pushes arrive and open the right page.

mod common;

use common::Mavie;
use mavie_rules::{Action::SendTest, Message, Page};

#[test]
fn asking_for_a_test_sends_one_push_that_opens_the_notifications_page() {
    let mut mavie = Mavie::new();

    let outcome = mavie.owner("2026-12-24 11:00", SendTest);

    let [push] = outcome.nudges.as_slice() else {
        panic!("expected one push, got {:?}", outcome.nudges);
    };
    assert_eq!(push.message, Message::Test);
    assert_eq!(push.opens, Page::Notifications);
}

#[test]
fn the_phone_gets_the_message_and_the_page_by_name() {
    let mut mavie = Mavie::new();

    let outcome = mavie.owner("2026-12-24 11:00", SendTest);

    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&outcome.nudges[0]).unwrap(),
        r#"{"message":"test","opens":"notifications"}"#
    );
}

#[test]
fn no_screen_claims_that_a_test_was_lost() {
    let mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");

    let next = mavie.screen("2026-12-24 11:01");

    assert!(!next.lacks(SendTest, &tapped));
}
