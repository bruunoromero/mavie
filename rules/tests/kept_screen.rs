//! The app keeps showing a screen while the phone sleeps or a request gets lost.

use crate::common;

use common::Mavie;
use mavie_rules::{
    Action::{CheckIn, UndoCheckIn},
    Habit::Movement,
};

#[test]
fn a_kept_screen_is_good_until_its_day_ends() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    let kept = mavie.screen("2026-12-24 11:00");

    assert!(kept.is_for(&mavie.now("2026-12-24 21:00")));
    assert!(kept.is_for(&mavie.now("2026-12-25 03:59")));
    assert!(!kept.is_for(&mavie.now("2026-12-25 04:00")));
}

#[test]
fn a_kept_screen_is_not_good_where_it_is_already_another_day() {
    let mut mavie = Mavie::new();
    let kept = mavie.screen("2026-12-24 21:00");

    mavie.travel_to("Asia/Tokyo");

    assert!(!kept.is_for(&mavie.now("2026-12-25 09:00")));
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_action_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");
    let before = mavie.screen("2026-12-24 11:01");
    assert!(before.lacks(&CheckIn(Movement), &tapped));
    assert!(!before.lacks(&UndoCheckIn(Movement), &tapped));

    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    let after = mavie.screen("2026-12-24 11:01");
    assert!(!after.lacks(&CheckIn(Movement), &tapped));
    assert!(after.lacks(&UndoCheckIn(Movement), &tapped));
}

#[test]
fn a_new_day_does_not_tell_whether_an_action_was_saved_the_day_before() {
    let mavie = Mavie::new();
    let tapped = mavie.now("2026-12-25 03:59");

    let next_day = mavie.screen("2026-12-25 04:00");

    assert!(!next_day.lacks(&CheckIn(Movement), &tapped));
}
