//! Mavie once asked which anime the owner watches on the treadmill, and doesn't any more. Phones
//! can still run an app that does.

mod common;

use common::Mavie;
use mavie_rules::{
    Action,
    Event::{AppOpened, Owner},
    Page, Situation,
    TinyVersion::TreadmillEpisode,
};
use serde_json::json;

/// With what an older version remembered.
fn who_said_it() -> Mavie {
    Mavie::stored(r#"{ "anime": { "name": "Frieren", "next_episode": 5 } }"#)
}

/// What an older app sends.
fn sent(action: serde_json::Value) -> Action {
    serde_json::from_value(action).unwrap()
}

#[test]
fn what_was_stored_is_kept_but_never_shown() {
    let mut mavie = who_said_it();
    let outcome = mavie.owner("2026-12-25 13:00", Action::ShrinkTo(TreadmillEpisode));

    let state = serde_json::to_string(&outcome.state).unwrap();
    assert!(state.contains(r#""anime":{"name":"Frieren","next_episode":5}"#));
    let at = "2026-12-25 13:01";
    let screen = mavie.screen(at);
    assert_eq!(
        screen.situation(&mavie.now(at)),
        Situation::Tiny(TreadmillEpisode)
    );
    assert!(!serde_json::to_string(&screen).unwrap().contains("Frieren"));
}

#[test]
fn an_older_app_that_still_sends_one_gets_the_screen_as_it_was() {
    let mut mavie = who_said_it();
    mavie.event("2026-12-25 09:00", AppOpened);
    let before = mavie.screen("2026-12-25 09:01");

    let next = json!({ "set_anime": { "name": "Haikyu", "next_episode": 1 } });
    let outcome = mavie.event("2026-12-25 09:01", Owner(sent(next)));

    assert_eq!(mavie.screen("2026-12-25 09:01"), before);
    let state = serde_json::to_string(&outcome.state).unwrap();
    assert!(state.contains("Frieren") && !state.contains("Haikyu"));
}

#[test]
fn its_old_address_leads_to_the_home() {
    assert_eq!(Page::at("/anime"), Page::Home);
}
