//! Not answering Mavie's question doesn't cancel the day: it goes by the Usual Slot.

mod common;

use common::{Mavie, answer, pick, set_day};
use mavie_rules::{
    Action::{CheckIn, TakeBackSkip},
    Answer::Skip,
    DayKind::{Home, Office},
    Habit::Movement,
    MovementSlot::{self, AfterWork, BeforeWork, Lunch},
    Screen,
    Situation::{GetUp, HomeDay, Night, Planned, Question, Started},
};

// The 25th is a Friday, a Home Day. The 28th, a Monday, is an Office Day.

fn unanswered_slot(mavie: &Mavie, local_time: &str) -> Option<MovementSlot> {
    mavie.screen(local_time).unanswered_slot
}

/// Mavie after the owner picked these slots, one each day, from the 18th on.
fn used_to(slots: &[MovementSlot]) -> Mavie {
    let mut mavie = Mavie::new();
    for (day, slot) in (18..).zip(slots) {
        mavie.owner(&format!("2026-12-{day} 10:00"), pick(*slot));
    }
    mavie
}

#[test]
fn the_usual_slot_is_after_work_until_there_is_history() {
    let mavie = Mavie::new();

    assert_eq!(unanswered_slot(&mavie, "2026-12-25 09:00"), Some(AfterWork));
}

#[test]
fn the_usual_slot_is_the_one_picked_on_most_days() {
    let mavie = used_to(&[Lunch, BeforeWork, Lunch, AfterWork]);

    assert_eq!(unanswered_slot(&mavie, "2026-12-25 09:00"), Some(Lunch));
}

#[test]
fn a_tie_goes_to_the_slot_picked_most_recently() {
    let mavie = used_to(&[Lunch, BeforeWork, BeforeWork, Lunch]);
    assert_eq!(unanswered_slot(&mavie, "2026-12-25 09:00"), Some(Lunch));

    let mavie = used_to(&[Lunch, Lunch, BeforeWork, BeforeWork]);
    assert_eq!(
        unanswered_slot(&mavie, "2026-12-25 09:00"),
        Some(BeforeWork)
    );
}

#[test]
fn only_the_last_pick_of_a_day_counts_and_neither_no_answer_nor_a_skip_is_one() {
    let mut mavie = used_to(&[Lunch]);
    for slot in [BeforeWork, AfterWork, BeforeWork, Lunch] {
        mavie.owner("2026-12-19 09:00", pick(slot));
    }
    mavie.owner("2026-12-20 09:00", pick(BeforeWork));
    // No answer on the 22nd, and a skip on the 25th.
    mavie.owner("2026-12-25 09:00", answer(Skip));

    assert_eq!(unanswered_slot(&mavie, "2026-12-26 09:00"), Some(Lunch));
}

#[test]
fn what_is_picked_today_only_matters_from_tomorrow_on() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));

    assert_eq!(unanswered_slot(&mavie, "2026-12-26 03:59"), Some(AfterWork));
    assert_eq!(unanswered_slot(&mavie, "2026-12-26 04:00"), Some(Lunch));
}

#[test]
fn an_unanswered_day_goes_on_like_one_with_that_slot_picked() {
    let mavie = used_to(&[Lunch]);

    assert_eq!(mavie.situation("2026-12-25 12:44:59"), Question);
    assert_eq!(mavie.situation("2026-12-25 12:45"), GetUp(Lunch));
    assert_eq!(mavie.situation("2026-12-25 20:00"), Night);

    // Without asking the backend too.
    let kept = mavie.screen("2026-12-25 09:00");
    let later = mavie.now("2026-12-25 12:45");
    assert_eq!(kept.situation(&later), GetUp(Lunch));
}

#[test]
fn an_answer_still_counts_after_the_usual_slot_came() {
    let mut mavie = used_to(&[BeforeWork]);
    assert_eq!(mavie.situation("2026-12-25 11:30"), GetUp(BeforeWork));

    mavie.owner("2026-12-25 11:30", pick(AfterWork));
    assert_eq!(mavie.situation("2026-12-25 11:30"), Planned(AfterWork));

    mavie.owner("2026-12-25 11:40", CheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 11:40"), Started);
}

#[test]
fn taking_back_a_skip_after_the_usual_slot_came_goes_straight_to_it() {
    let mut mavie = used_to(&[BeforeWork]);
    mavie.owner("2026-12-25 10:00", answer(Skip));

    mavie.owner("2026-12-25 12:00", TakeBackSkip);

    assert_eq!(mavie.situation("2026-12-25 12:00"), GetUp(BeforeWork));
}

#[test]
fn a_day_that_became_a_home_day_too_late_for_the_usual_slot_gets_the_next_one() {
    let day = "2026-12-28";
    for (at, slot, now) in [
        ("10:44", Some(BeforeWork), Question),
        ("10:59", Some(BeforeWork), GetUp(BeforeWork)),
        ("11:00", Some(Lunch), Question),
        ("14:00", Some(AfterWork), Question),
        ("19:00", None, HomeDay),
    ] {
        let at = format!("2026-12-28 {at}");
        let mut mavie = used_to(&[BeforeWork]);
        mavie.owner(&at, set_day(day, Home));
        assert_eq!(unanswered_slot(&mavie, &at), slot, "at {at}");
        assert_eq!(mavie.situation(&at), now, "at {at}");
    }
}

#[test]
fn only_the_flip_itself_moves_the_unanswered_slot() {
    let day = "2026-12-28";
    let mut mavie = used_to(&[BeforeWork]);
    mavie.owner("2026-12-28 09:00", set_day(day, Home));

    // A repeated request, and a flip of another day.
    mavie.owner("2026-12-28 12:00", set_day(day, Home));
    mavie.owner("2026-12-28 12:01", set_day("2026-12-30", Home));
    assert_eq!(mavie.situation("2026-12-28 12:01"), GetUp(BeforeWork));
    assert_eq!(
        unanswered_slot(&mavie, "2026-12-30 09:00"),
        Some(BeforeWork)
    );

    mavie.owner("2026-12-28 12:02", set_day(day, Office));
    mavie.owner("2026-12-28 12:03", set_day(day, Home));
    assert_eq!(unanswered_slot(&mavie, "2026-12-28 12:03"), Some(Lunch));
}

#[test]
fn the_screen_of_an_older_backend_just_asks_while_a_slot_is_left() {
    let mavie = Mavie::new();
    let mut older = serde_json::to_value(mavie.screen("2026-12-25 09:00")).unwrap();
    older.as_object_mut().unwrap().remove("unanswered_slot");
    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.situation(&mavie.now("2026-12-25 18:59")), Question);
    assert_eq!(older.situation(&mavie.now("2026-12-25 19:00")), HomeDay);
}
