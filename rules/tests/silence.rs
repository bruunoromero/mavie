//! Not answering Mavie's question doesn't cancel the day: the usual slot is used instead.

mod common;

use common::Mavie;
use mavie_rules::{
    Action::{self, CheckIn, SetDay, TakeBackSkip},
    Answer::{Skip, Slot},
    DayKind::{Home, Office},
    Habit::Movement,
    MovementSlot::{self, AfterWork, BeforeWork, Lunch},
    Screen,
    Situation::{self, HomeDay, Night, Planned, Question, SlotCame, Started},
};

// The 25th is a Friday, a Home Day. The 28th, a Monday, is an Office Day.

fn situation(mavie: &Mavie, local_time: &str) -> Situation {
    mavie.screen(local_time).situation(&mavie.now(local_time))
}

fn silent_slot(mavie: &Mavie, local_time: &str) -> Option<MovementSlot> {
    mavie.screen(local_time).silent_slot
}

fn pick(slot: MovementSlot) -> Action {
    Action::Answer(Slot(slot))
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
fn silence_means_after_work_until_there_is_history() {
    let mavie = Mavie::new();

    assert_eq!(silent_slot(&mavie, "2026-12-25 09:00"), Some(AfterWork));
}

#[test]
fn silence_means_the_slot_picked_on_most_days() {
    let mavie = used_to(&[Lunch, BeforeWork, Lunch, AfterWork]);

    assert_eq!(silent_slot(&mavie, "2026-12-25 09:00"), Some(Lunch));
}

#[test]
fn a_tie_goes_to_the_slot_picked_most_recently() {
    let mavie = used_to(&[Lunch, BeforeWork, BeforeWork, Lunch]);
    assert_eq!(silent_slot(&mavie, "2026-12-25 09:00"), Some(Lunch));

    let mavie = used_to(&[Lunch, Lunch, BeforeWork, BeforeWork]);
    assert_eq!(silent_slot(&mavie, "2026-12-25 09:00"), Some(BeforeWork));
}

#[test]
fn only_the_last_pick_of_a_day_counts_and_neither_silence_nor_a_skip_is_one() {
    let mut mavie = used_to(&[Lunch]);
    for slot in [BeforeWork, AfterWork, BeforeWork, Lunch] {
        mavie.owner("2026-12-19 09:00", pick(slot));
    }
    mavie.owner("2026-12-20 09:00", pick(BeforeWork));
    // Silent on the 22nd, and a skip on the 25th.
    mavie.owner("2026-12-25 09:00", Action::Answer(Skip));

    assert_eq!(silent_slot(&mavie, "2026-12-26 09:00"), Some(Lunch));
}

#[test]
fn what_is_picked_today_only_matters_from_tomorrow_on() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));

    assert_eq!(silent_slot(&mavie, "2026-12-26 03:59"), Some(AfterWork));
    assert_eq!(silent_slot(&mavie, "2026-12-26 04:00"), Some(Lunch));
}

#[test]
fn an_unanswered_day_goes_on_like_one_with_that_slot_picked() {
    let mavie = used_to(&[Lunch]);

    assert_eq!(situation(&mavie, "2026-12-25 12:59:59"), Question);
    assert_eq!(situation(&mavie, "2026-12-25 13:00"), SlotCame(Lunch));
    assert_eq!(situation(&mavie, "2026-12-25 20:00"), Night);

    // Without a connection too.
    let kept = mavie.screen("2026-12-25 09:00");
    let later = mavie.now("2026-12-25 13:00");
    assert_eq!(kept.situation(&later), SlotCame(Lunch));
}

#[test]
fn an_answer_still_counts_after_silence_was_taken_for_one() {
    let mut mavie = used_to(&[BeforeWork]);
    assert_eq!(situation(&mavie, "2026-12-25 11:30"), SlotCame(BeforeWork));

    mavie.owner("2026-12-25 11:30", pick(AfterWork));
    assert_eq!(situation(&mavie, "2026-12-25 11:30"), Planned(AfterWork));

    mavie.owner("2026-12-25 11:40", CheckIn(Movement));
    assert_eq!(situation(&mavie, "2026-12-25 11:40"), Started);
}

#[test]
fn taking_back_a_skip_after_the_usual_slot_came_goes_straight_to_it() {
    let mut mavie = used_to(&[BeforeWork]);
    mavie.owner("2026-12-25 10:00", Action::Answer(Skip));

    mavie.owner("2026-12-25 12:00", TakeBackSkip);

    assert_eq!(situation(&mavie, "2026-12-25 12:00"), SlotCame(BeforeWork));
}

#[test]
fn a_day_that_became_a_home_day_too_late_for_the_usual_slot_gets_the_next_one() {
    let day = "2026-12-28".parse().unwrap();
    for (at, silence, now) in [
        ("10:59", Some(BeforeWork), Question),
        ("11:00", Some(Lunch), Question),
        ("14:00", Some(AfterWork), Question),
        ("19:00", None, HomeDay),
    ] {
        let at = format!("2026-12-28 {at}");
        let mut mavie = used_to(&[BeforeWork]);
        mavie.owner(&at, SetDay { day, kind: Home });
        assert_eq!(silent_slot(&mavie, &at), silence, "at {at}");
        assert_eq!(situation(&mavie, &at), now, "at {at}");
    }
}

#[test]
fn only_the_flip_itself_moves_the_silent_slot() {
    let day = "2026-12-28".parse().unwrap();
    let mut mavie = used_to(&[BeforeWork]);
    mavie.owner("2026-12-28 09:00", SetDay { day, kind: Home });

    // A repeated request, and a flip of another day.
    mavie.owner("2026-12-28 12:00", SetDay { day, kind: Home });
    let wednesday = "2026-12-30".parse().unwrap();
    mavie.owner(
        "2026-12-28 12:01",
        SetDay {
            day: wednesday,
            kind: Home,
        },
    );
    assert_eq!(situation(&mavie, "2026-12-28 12:01"), SlotCame(BeforeWork));
    assert_eq!(silent_slot(&mavie, "2026-12-30 09:00"), Some(BeforeWork));

    mavie.owner("2026-12-28 12:02", SetDay { day, kind: Office });
    mavie.owner("2026-12-28 12:03", SetDay { day, kind: Home });
    assert_eq!(silent_slot(&mavie, "2026-12-28 12:03"), Some(Lunch));
}

#[test]
fn the_screen_of_an_older_backend_just_asks_while_a_slot_is_left() {
    let mavie = Mavie::new();
    let mut older = serde_json::to_value(mavie.screen("2026-12-25 09:00")).unwrap();
    older.as_object_mut().unwrap().remove("silent_slot");
    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.situation(&mavie.now("2026-12-25 18:59")), Question);
    assert_eq!(older.situation(&mavie.now("2026-12-25 19:00")), HomeDay);
}
