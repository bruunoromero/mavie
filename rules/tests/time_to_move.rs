//! When it is time, one tap is the check-in.

use crate::common;

use common::{Mavie, pick};
use mavie_rules::{
    Action::{CheckIn, UndoCheckIn},
    Habit::Movement,
    MovementSlot::{self, AfterWork, BeforeWork, Lunch},
    Situation::{GetUp, Planned, Question, Started},
};

// The 25th is a Friday, a Home Day.

/// Mavie on that day, with this slot picked in the morning.
fn planned(slot: MovementSlot) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(slot));
    mavie
}

#[test]
fn it_is_time_from_the_first_nudge_on() {
    for (slot, just_before, nudged_from) in [
        (BeforeWork, "10:44:59", "10:45"),
        (Lunch, "12:44:59", "12:45"),
        (AfterWork, "18:44:59", "18:45"),
    ] {
        let mavie = planned(slot);

        let before = mavie.situation(&format!("2026-12-25 {just_before}"));
        assert_eq!(before, Planned(slot));
        let from_then_on = mavie.situation(&format!("2026-12-25 {nudged_from}"));
        assert_eq!(from_then_on, GetUp(slot));
    }
}

#[test]
fn a_day_without_an_answer_gets_to_it_too() {
    let mavie = Mavie::new();

    assert_eq!(mavie.situation("2026-12-25 18:44"), Question);
    assert_eq!(mavie.situation("2026-12-25 18:45"), GetUp(AfterWork));
}

#[test]
fn it_knows_whether_the_slot_already_came() {
    let kept = planned(Lunch).screen("2026-12-25 12:50");
    let came = |local_time| kept.slot_came(&Mavie::new().now(local_time));

    assert!(!came("2026-12-25 12:45"));
    assert!(!came("2026-12-25 12:59:59"));
    assert!(came("2026-12-25 13:00"));

    // So does the one without an answer.
    let unanswered = Mavie::new();
    let screen = unanswered.screen("2026-12-25 18:50");
    assert!(!screen.slot_came(&unanswered.now("2026-12-25 18:59")));
    assert!(screen.slot_came(&unanswered.now("2026-12-25 19:00")));
}

#[test]
fn one_tap_is_the_check_in_and_undoing_it_leads_back() {
    let mut mavie = planned(AfterWork);
    assert_eq!(mavie.situation("2026-12-25 18:45"), GetUp(AfterWork));

    mavie.owner("2026-12-25 18:50", CheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 18:50"), Started);

    mavie.owner("2026-12-25 18:51", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 18:51"), GetUp(AfterWork));
}
