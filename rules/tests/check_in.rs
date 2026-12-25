mod common;

use common::{Mavie, SAO_PAULO};
use mavie_rules::{
    Action::{CheckIn, UndoCheckIn},
    Event,
    Habit::Movement,
};

#[test]
fn a_check_in_is_still_there_later_that_day() {
    let mut mavie = Mavie::new();
    let before = mavie.screen("2026-12-24 11:00");
    assert_eq!(before.habit, Movement);
    assert!(!before.checked_in);

    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert!(mavie.screen("2026-12-24 21:00").checked_in);
}

#[test]
fn a_mistaken_check_in_can_be_undone_and_made_again() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    mavie.owner("2026-12-24 11:01", UndoCheckIn(Movement));
    assert!(!mavie.screen("2026-12-24 11:01").checked_in);

    mavie.owner("2026-12-24 19:00", CheckIn(Movement));
    assert!(mavie.screen("2026-12-24 19:00").checked_in);
}

#[test]
fn a_double_tap_is_one_check_in() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    mavie.owner("2026-12-24 11:01", UndoCheckIn(Movement));

    assert!(!mavie.screen("2026-12-24 11:01").checked_in);
}

#[test]
fn undoing_today_leaves_earlier_days_alone() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    mavie.owner("2026-12-25 11:00", UndoCheckIn(Movement));

    assert!(!mavie.screen("2026-12-25 11:00").checked_in);
    assert!(mavie.screen("2026-12-24 21:00").checked_in);
}

#[test]
fn a_check_in_after_midnight_counts_for_the_day_still_being_lived() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 00:30", CheckIn(Movement));

    assert!(mavie.screen("2026-12-24 23:00").checked_in);
    assert!(mavie.screen("2026-12-25 03:59").checked_in);
    assert!(!mavie.screen("2026-12-25 04:00").checked_in);
}

#[test]
fn today_follows_the_phone_when_the_owner_travels() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 21:00", CheckIn(Movement));

    // The same moment is already the morning of the 25th in Tokyo.
    mavie.travel_to("Asia/Tokyo");
    assert!(!mavie.screen("2026-12-25 09:00").checked_in);
    mavie.owner("2026-12-25 09:00", CheckIn(Movement));

    mavie.travel_to(SAO_PAULO);
    assert!(mavie.screen("2026-12-24 21:30").checked_in);
    assert!(mavie.screen("2026-12-25 11:00").checked_in);
}

#[test]
fn checking_in_sends_nothing_and_schedules_nothing() {
    let mut mavie = Mavie::new();
    let before = mavie.event("2026-12-24 10:59", Event::AlarmFired);

    let outcome = mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert_eq!(outcome.pushes, []);
    assert_eq!(outcome.next_wake, before.next_wake);
}

#[test]
fn a_stray_alarm_changes_nothing() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    let outcome = mavie.event("2026-12-24 12:00", Event::AlarmFired);

    assert_eq!(outcome.pushes, []);
    assert!(mavie.screen("2026-12-24 12:00").checked_in);
}
