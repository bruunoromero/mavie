//! The app shows one thing, the one that matters now.

use crate::common;

use common::{Mavie, set_day};
use mavie_rules::{
    Action::{CheckIn, UndoCheckIn},
    DayKind::{Home, Office},
    Habit::Movement,
    Situation::{Night, OfficeDay, Question, Started},
};

#[test]
fn only_a_home_day_asks_for_movement() {
    let mavie = Mavie::new();

    // A Thursday, and then a Friday.
    assert_eq!(mavie.situation("2026-12-24 11:00"), OfficeDay);
    assert_eq!(mavie.situation("2026-12-25 11:00"), Question);
}

#[test]
fn flipping_today_changes_what_matters_at_once() {
    let mut mavie = Mavie::new();
    let day = "2026-12-24";

    mavie.owner("2026-12-24 11:00", set_day(day, Home));
    assert_eq!(mavie.situation("2026-12-24 11:00"), Question);

    mavie.owner("2026-12-24 11:01", set_day(day, Office));
    assert_eq!(mavie.situation("2026-12-24 11:01"), OfficeDay);
}

#[test]
fn a_check_in_wins_on_any_day_until_it_is_undone() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert_eq!(mavie.situation("2026-12-24 11:00"), Started);
    assert_eq!(mavie.situation("2026-12-25 03:59"), Started);

    mavie.owner("2026-12-24 12:00", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-24 12:00"), OfficeDay);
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
