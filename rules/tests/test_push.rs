//! The owner sends themselves a push, to see that pushes arrive and open the right page.

mod common;

use common::Mavie;
use mavie_rules::{Action::SendTest, Message, Page};
use std::time::Duration;

#[test]
fn asking_for_a_test_sends_one_push_that_opens_the_notifications_page() {
    let mut mavie = Mavie::new();

    let outcome = mavie.owner("2026-12-24 11:00", SendTest);

    let [push] = outcome.pushes.as_slice() else {
        panic!("expected one push, got {:?}", outcome.pushes);
    };
    assert_eq!(push.message, Message::Test);
    assert_eq!(push.opens, Page::Notifications);
}

#[test]
fn a_test_asked_for_at_night_is_sent_and_may_still_arrive_after_midnight() {
    let mut mavie = Mavie::new();

    let outcome = mavie.owner("2026-12-24 23:50", SendTest);

    assert_eq!(outcome.pushes[0].useful_for, Duration::from_secs(60 * 60));
    assert_eq!(mavie.owner("2026-12-25 02:00", SendTest).pushes.len(), 1);
}

#[test]
fn asking_again_sends_another_test() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", SendTest);

    let again = mavie.owner("2026-12-24 11:00", SendTest);

    assert_eq!(again.pushes.len(), 1);
}

#[test]
fn the_phone_gets_the_message_and_the_page_by_name() {
    let mut mavie = Mavie::new();

    let outcome = mavie.owner("2026-12-24 11:00", SendTest);

    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&outcome.pushes[0]).unwrap(),
        r#"{"message":"test","opens":"notifications"}"#
    );
}

#[test]
fn no_screen_claims_that_a_test_was_lost() {
    let mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");

    let next = mavie.screen("2026-12-24 11:01");

    assert!(!next.lacks(&SendTest, &tapped));
}
