//! Which page a tapped push opens, by the address that it has.

use crate::common;

use common::sent_on;
use mavie_rules::{FROM_PUSH, Message, Page};

#[test]
fn every_page_is_found_again_by_its_address() {
    for page in [
        Page::Home,
        Page::Settings,
        Page::Invitations,
        Page::DeleteAccount,
        Page::Fuel,
        Page::DeletedFuel,
        Page::WriteFuel,
        Page::Times,
        Page::WorkoutPlan,
        Page::Routine,
        Page::RoutineExercise,
        Page::Meals,
        Page::Workout,
    ] {
        assert_eq!(Page::at(page.path()), page);
        // The service worker makes the address from the name.
        let name = serde_json::to_string(&page).unwrap();
        assert_eq!(Page::at(&format!("/{}", name.trim_matches('"'))), page);
    }
    assert_eq!(Page::at("/no_such_page"), Page::Home);
}

#[test]
fn a_push_opens_its_page_with_a_sign_that_it_was_tapped() {
    let sent = sent_on("2026-12-25", &[]);
    let of = |message| &sent.iter().find(|(_, it)| it.message == message).unwrap().1;

    assert_eq!(of(Message::NudgeFirst).address(), "/?tapped");
    assert_eq!(of(Message::Meals).address(), "/meals?tapped");
    for (_, push) in &sent {
        assert_eq!(
            push.address().strip_suffix(FROM_PUSH),
            Some(push.opens.path())
        );
    }
}
