//! Water: the owner counts bottles of 890 ml, with two a day as the target.

mod common;

use common::{Mavie, SAO_PAULO};
use mavie_rules::{
    Action::{AddBottle, CheckIn},
    BottleResponse,
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    Message, Push, Screen, Situation,
};

/// Taps the button of the home's screen.
fn tap(mavie: &mut Mavie, local_time: &str) {
    let action = mavie.screen(local_time).add_bottle();
    mavie.owner(local_time, action);
}

#[test]
fn each_tap_adds_a_bottle_and_a_repeated_request_none() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.screen("2026-12-24 09:00").bottles, 0);

    tap(&mut mavie, "2026-12-24 09:00");
    assert_eq!(mavie.screen("2026-12-24 09:00").bottles, 1);
    tap(&mut mavie, "2026-12-24 15:00");
    assert_eq!(mavie.screen("2026-12-24 15:00").bottles, 2);

    let day = "2026-12-24".parse().unwrap();
    for _ in 0..2 {
        mavie.owner("2026-12-24 21:00", AddBottle { day, makes: 3 });
    }
    assert_eq!(mavie.screen("2026-12-24 21:00").bottles, 3);
}

#[test]
fn the_count_starts_again_when_the_day_ends_at_four() {
    let mut mavie = Mavie::new();
    tap(&mut mavie, "2026-12-24 23:00");
    tap(&mut mavie, "2026-12-25 03:59");
    assert_eq!(mavie.screen("2026-12-25 03:59").bottles, 2);

    assert_eq!(mavie.screen("2026-12-25 04:00").bottles, 0);
    tap(&mut mavie, "2026-12-25 04:00");
    assert_eq!(mavie.screen("2026-12-25 04:00").bottles, 1);
}

#[test]
fn a_tap_that_comes_on_another_day_counts_for_neither() {
    let mut mavie = Mavie::new();
    tap(&mut mavie, "2026-12-24 09:00");
    let late = mavie.screen("2026-12-24 09:00").add_bottle();

    mavie.owner("2026-12-25 04:00", late);

    assert_eq!(mavie.screen("2026-12-25 04:00").bottles, 0);
    assert_eq!(mavie.screen("2026-12-24 23:00").bottles, 1);
}

#[test]
fn travelling_back_to_the_day_before_finds_its_bottles() {
    let mut mavie = Mavie::new();
    tap(&mut mavie, "2026-12-24 21:00");
    mavie.travel_to("Asia/Tokyo");
    tap(&mut mavie, "2026-12-25 09:30");
    assert_eq!(mavie.screen("2026-12-25 09:30").bottles, 1);

    mavie.travel_to(SAO_PAULO);

    assert_eq!(mavie.screen("2026-12-24 22:00").bottles, 1);
    tap(&mut mavie, "2026-12-24 22:00");
    assert_eq!(mavie.screen("2026-12-24 22:00").bottles, 2);
    assert_eq!(mavie.screen("2026-12-25 09:00").bottles, 1);
}

#[test]
fn no_history_is_kept() {
    let mut mavie = Mavie::new();
    for day in 10..=24 {
        tap(&mut mavie, &format!("2026-12-{day} 09:00"));
    }
    let stored = serde_json::to_value(mavie.event("2026-12-24 10:00", AppOpened).state).unwrap();
    let days: Vec<_> = stored["bottles"].as_object().unwrap().keys().collect();
    assert_eq!(days, ["2026-12-23", "2026-12-24"]);
}

#[test]
fn a_slip_cannot_log_a_flood() {
    let mut mavie = Mavie::new();
    let day = "2026-12-24".parse().unwrap();
    let flood = AddBottle { day, makes: 255 };
    let tapped = mavie.now("2026-12-24 09:00");

    mavie.owner("2026-12-24 09:00", flood.clone());

    let screen = mavie.screen("2026-12-24 09:00");
    assert_eq!(screen.bottles, 20);
    // Trying again would change nothing, so nobody hears that it failed.
    assert!(!screen.lacks(&flood, &tapped));
    tap(&mut mavie, "2026-12-24 09:00");
    assert_eq!(mavie.screen("2026-12-24 09:00").bottles, 20);
}

#[test]
fn a_tap_can_be_undone() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.screen("2026-12-24 09:00").undo_bottle(), None);
    tap(&mut mavie, "2026-12-24 09:00");
    tap(&mut mavie, "2026-12-24 09:00");

    let undo = mavie.screen("2026-12-24 09:00").undo_bottle().unwrap();
    for _ in 0..2 {
        mavie.owner("2026-12-24 09:01", undo.clone());
    }

    assert_eq!(mavie.screen("2026-12-24 09:01").bottles, 1);
    mavie.owner("2026-12-25 09:00", undo);
    assert_eq!(mavie.screen("2026-12-25 09:00").bottles, 0);
}

#[test]
fn two_are_the_target_and_more_are_welcome() {
    let mut mavie = Mavie::new();
    let mut seen = Vec::new();
    for _ in 0..4 {
        let action = mavie.screen("2026-12-24 09:00").add_bottle();
        mavie.owner("2026-12-24 09:00", action.clone());
        let screen = mavie.screen("2026-12-24 09:00");
        let response = screen.bottle_response(&action).unwrap();
        seen.push((screen.bottles_target(), response));
    }
    assert_eq!(
        seen,
        [
            (Some(2), BottleResponse::First),
            (Some(2), BottleResponse::Target),
            (None, BottleResponse::More),
            (None, BottleResponse::More),
        ]
    );
}

#[test]
fn only_a_saved_bottle_of_today_gets_a_response() {
    let mut mavie = Mavie::new();
    let add = mavie.screen("2026-12-24 09:00").add_bottle();
    let unsaved = mavie.screen("2026-12-24 09:00");
    assert_eq!(unsaved.bottle_response(&add), None);

    mavie.owner("2026-12-24 09:00", add.clone());
    assert_eq!(mavie.screen("2026-12-25 09:00").bottle_response(&add), None);

    tap(&mut mavie, "2026-12-24 10:00");
    let undo = mavie.screen("2026-12-24 10:00").undo_bottle().unwrap();
    mavie.owner("2026-12-24 10:00", undo.clone());
    let undone = mavie.screen("2026-12-24 10:00");
    assert_eq!(undone.bottle_response(&undo), None);
    assert_eq!(undone.bottle_response(&CheckIn(Movement)), None);
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_tap_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 09:00");
    let before = mavie.screen("2026-12-24 09:00");
    let add = before.add_bottle();
    assert!(before.lacks(&add, &tapped));
    // Another day's proves nothing.
    assert!(!mavie.screen("2026-12-25 09:00").lacks(&add, &tapped));

    mavie.owner("2026-12-24 09:00", add.clone());

    let after = mavie.screen("2026-12-24 09:00");
    assert!(!after.lacks(&add, &tapped));
    assert!(after.lacks(&after.undo_bottle().unwrap(), &tapped));
}

#[test]
fn a_bottle_changes_nothing_about_movement() {
    // A Lapse: the fourth Home Day without a check-in.
    let mut with = Mavie::new();
    with.event("2026-12-24 20:00", AppOpened);
    let mut without = with.clone();
    for at in ["2026-12-25 18:50", "2026-12-26 12:00", "2026-12-29 09:00"] {
        let action = with.screen(at).add_bottle();
        let after = with.owner(at, action.clone());
        let opened = without.event(at, AppOpened);

        assert!(after.pushes.is_empty());
        assert_eq!(after.next_wake, opened.next_wake, "{at}");
        assert_eq!(with.situation(at), without.situation(at), "{at}");
        let screen = with.screen(at);
        let now = with.now(at);
        assert_eq!(screen.celebration(&action, &now, &now), None);
        assert_eq!(screen.flowers(), without.screen(at).flowers());
        assert!(!screen.checked_in);
    }
    assert_eq!(with.situation("2026-12-29 09:00"), Situation::Comeback);
}

#[test]
fn a_bottle_ends_an_absence() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 20:00", AppOpened);
    let quiet = mavie.event("2027-01-12 09:00", AlarmFired);
    let mut without = mavie.clone();
    let first = |sent: Vec<(String, Push)>| sent.first().map(|(_, push)| push.message);
    let sent = without.alarms_until("2027-01-12 23:00", quiet.next_wake);
    assert_eq!(first(sent), Some(Message::Weekly));

    let add = mavie.screen("2027-01-12 09:00").add_bottle();
    let after = mavie.owner("2027-01-12 09:00", add);

    let sent = mavie.alarms_until("2027-01-12 23:00", after.next_wake);
    assert_eq!(first(sent), Some(Message::Comeback));
}

#[test]
fn older_versions_knew_no_bottles() {
    let mut mavie = Mavie::stored(r#"{"anime":{"name":"Frieren","next_episode":5}}"#);
    assert_eq!(mavie.screen("2026-12-24 09:00").bottles, 0);
    tap(&mut mavie, "2026-12-24 09:00");
    let mut older = serde_json::to_value(mavie.screen("2026-12-24 09:00")).unwrap();
    older.as_object_mut().unwrap().remove("bottles").unwrap();

    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.bottles, 0);
}
