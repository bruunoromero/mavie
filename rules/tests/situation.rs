//! The app shows one thing, the one that matters now.

mod common;

use common::Mavie;
use mavie_rules::{
    Action::{CheckIn, SetDay, UndoCheckIn},
    DayKind::{Home, Office},
    Habit::Movement,
    Screen,
    Situation::{self, Night, OfficeDay, Question, Started, Unplanned},
};

fn situation(mavie: &Mavie, local_time: &str) -> Situation {
    mavie.screen(local_time).situation(&mavie.now(local_time))
}

#[test]
fn only_a_home_day_asks_for_movement() {
    let mavie = Mavie::new();

    // A Thursday, and then a Friday.
    assert_eq!(situation(&mavie, "2026-12-24 11:00"), OfficeDay);
    assert_eq!(situation(&mavie, "2026-12-25 11:00"), Question);
}

#[test]
fn flipping_today_changes_what_matters_at_once() {
    let mut mavie = Mavie::new();
    let day = "2026-12-24".parse().unwrap();

    mavie.owner("2026-12-24 11:00", SetDay { day, kind: Home });
    assert_eq!(situation(&mavie, "2026-12-24 11:00"), Question);

    mavie.owner("2026-12-24 11:01", SetDay { day, kind: Office });
    assert_eq!(situation(&mavie, "2026-12-24 11:01"), OfficeDay);
}

#[test]
fn a_check_in_wins_on_any_day_until_it_is_undone() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert_eq!(situation(&mavie, "2026-12-24 11:00"), Started);
    assert_eq!(situation(&mavie, "2026-12-25 03:59"), Started);

    mavie.owner("2026-12-24 12:00", UndoCheckIn(Movement));
    assert_eq!(situation(&mavie, "2026-12-24 12:00"), OfficeDay);
}

#[test]
fn a_kept_screen_moves_on_to_the_night_by_itself() {
    let mavie = Mavie::new();
    for day in ["2026-12-24", "2026-12-25"] {
        let kept = mavie.screen(&format!("{day} 11:00"));

        assert_ne!(kept.situation(&mavie.now(&format!("{day} 19:59"))), Night);
        assert_eq!(kept.situation(&mavie.now(&format!("{day} 20:00"))), Night);
    }
}

#[test]
fn the_screen_of_an_older_backend_knows_no_days() {
    let mavie = Mavie::new();
    let mut older = serde_json::to_value(mavie.screen("2026-12-24 11:00")).unwrap();
    older.as_object_mut().unwrap().remove("days");
    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.situation(&mavie.now("2026-12-24 11:00")), Unplanned);
    assert_eq!(older.situation(&mavie.now("2026-12-24 21:00")), Night);
}
