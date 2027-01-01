//! What Mavie points out on the home, once, right after the welcome.

use crate::common::*;
use mavie_rules::{Action, Event, Proposal, WelcomeStep};

const NOON: &str = "2026-12-25 12:00";

fn is_due(mavie: &Mavie, at: &str) -> bool {
    mavie.screen(at).is_tour_due()
}

#[test]
fn it_follows_the_welcome_and_comes_back_until_it_is_ended() {
    let mut mavie = new_owner();
    mavie.owner(NOON, Action::Welcome(WelcomeStep::Pushes));
    assert!(!is_due(&mavie, NOON));
    mavie.owner(NOON, Action::EndWelcome);
    assert!(is_due(&mavie, NOON));
    mavie.event("2026-12-27 12:00", Event::AppOpened);
    assert!(is_due(&mavie, "2026-12-27 12:00"));
    assert!(!mavie.screen("2026-12-27 12:00").speaks_of_pushes());

    mavie.owner("2026-12-27 12:01", Action::EndTour);
    // Repeating it changes nothing.
    mavie.owner("2026-12-27 12:01", Action::EndTour);
    assert!(!is_due(&mavie, "2026-12-27 12:01"));
    assert!(mavie.screen("2026-12-27 12:01").speaks_of_pushes());
}

#[test]
fn whoever_was_there_before_never_sees_it() {
    assert!(!is_due(&Mavie::stored("{}"), NOON));
}

#[test]
fn leaving_during_it_stops_no_push() {
    let mut mavie = new_owner();
    let outcome = mavie.owner(NOON, Action::EndWelcome);
    assert!(!mavie.nudges_of("2026-12-25", outcome).is_empty());
}

#[test]
fn it_waits_until_the_owner_is_back_from_a_vacation() {
    let mut mavie = new_owner();
    mavie.owner(NOON, Action::EndWelcome);
    // On another device.
    let back = day("2026-12-28");
    mavie.owner(NOON, Action::GoOnVacation { back });
    assert!(!is_due(&mavie, NOON));
    assert!(is_due(&mavie, "2026-12-28 12:00"));
}

#[test]
fn a_plan_is_proposed_on_the_day_after_it() {
    let mut mavie = new_owner();
    let proposal = |mavie: &Mavie, at: &str| mavie.screen(at).proposal(&mavie.now(at));
    mavie.owner(NOON, Action::EndWelcome);
    assert_eq!(proposal(&mavie, NOON), None);
    mavie.event("2026-12-26 12:00", Event::AppOpened);
    assert_eq!(proposal(&mavie, "2026-12-26 12:00"), None);
    mavie.owner("2026-12-26 12:01", Action::EndTour);
    mavie.event("2026-12-26 13:00", Event::AppOpened);
    assert_eq!(proposal(&mavie, "2026-12-26 13:00"), None);
    mavie.event("2026-12-27 12:00", Event::AppOpened);
    assert_eq!(
        proposal(&mavie, "2026-12-27 12:00"),
        Some(Proposal::WorkoutPlan)
    );
}

#[test]
fn an_end_that_was_lost_is_noticed() {
    let mut mavie = new_owner();
    let now = mavie.now(NOON);
    mavie.owner(NOON, Action::EndWelcome);
    assert!(mavie.screen_at(&now).lacks(&Action::EndTour, &now));
    mavie.event_at(&now, Event::Owner(Action::EndTour));
    assert!(!mavie.screen_at(&now).lacks(&Action::EndTour, &now));
}
