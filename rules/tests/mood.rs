//! How Mavie is doing follows the time of day and the check-in, never what is missing.

use crate::common;

use common::Mavie;
use mavie_rules::{
    Action::{CheckIn, UndoCheckIn},
    Habit::Movement,
    Mood::{self, Asleep, Happy, Ready},
    mood, sky,
};

fn mood_at(mavie: &Mavie, local_time: &str) -> Mood {
    let checked_in = mavie.screen(local_time).checked_in;
    mood(sky(&mavie.now(local_time)), checked_in)
}

#[test]
fn mavie_is_ready_all_day_and_sleeps_at_night() {
    let mavie = Mavie::new();
    assert_eq!(mood_at(&mavie, "2026-12-24 04:59"), Asleep);
    assert_eq!(mood_at(&mavie, "2026-12-24 05:00"), Ready);
    assert_eq!(mood_at(&mavie, "2026-12-24 14:00"), Ready);
    assert_eq!(mood_at(&mavie, "2026-12-24 19:59"), Ready);
    assert_eq!(mood_at(&mavie, "2026-12-24 20:00"), Asleep);
}

#[test]
fn a_check_in_makes_mavie_happy_for_the_rest_of_the_day() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert_eq!(mood_at(&mavie, "2026-12-24 11:00"), Happy);
    assert_eq!(mood_at(&mavie, "2026-12-24 22:00"), Happy);
    assert_eq!(mood_at(&mavie, "2026-12-25 03:59"), Happy);
    assert_eq!(mood_at(&mavie, "2026-12-25 04:00"), Asleep);
    assert_eq!(mood_at(&mavie, "2026-12-25 11:00"), Ready);
}

#[test]
fn a_check_in_at_night_wakes_mavie_until_it_is_undone() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 22:00", CheckIn(Movement));
    assert_eq!(mood_at(&mavie, "2026-12-24 22:00"), Happy);

    mavie.owner("2026-12-24 22:01", UndoCheckIn(Movement));
    assert_eq!(mood_at(&mavie, "2026-12-24 22:01"), Asleep);
}

#[test]
fn after_a_quiet_week_mavie_is_as_ready_as_ever() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-17 11:00", CheckIn(Movement));

    assert_eq!(mood_at(&mavie, "2026-12-24 11:00"), Ready);
}
