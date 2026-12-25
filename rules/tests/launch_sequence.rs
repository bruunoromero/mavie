//! Two short steps carry the owner to the check-in: get up, then say when they arrive.

mod common;

use common::{Mavie, answer, pick, set_day};
use mavie_rules::{
    Action::{self, CheckIn, SetOff, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Habit::Movement,
    MovementSlot::{self, AfterWork, BeforeWork, Lunch},
    Screen,
    Situation::{GetUp, OfficeDay, OnTheWay, Planned, Question, Skipped, Started},
};

// The 25th is a Friday, a Home Day.

/// Mavie on that day, with this slot picked in the morning.
fn planned(slot: MovementSlot) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(slot));
    mavie
}

#[test]
fn the_first_step_is_there_from_the_first_nudge_on() {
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
fn the_first_step_knows_whether_the_slot_already_came() {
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
fn two_taps_lead_from_the_first_step_to_the_check_in() {
    let mut mavie = planned(AfterWork);
    assert_eq!(mavie.situation("2026-12-25 18:45"), GetUp(AfterWork));

    mavie.owner("2026-12-25 18:50", SetOff);
    assert_eq!(mavie.situation("2026-12-25 18:50"), OnTheWay);

    mavie.owner("2026-12-25 19:05", CheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 19:05"), Started);
}

#[test]
fn whoever_already_wants_to_go_starts_at_the_second_step() {
    let mut mavie = planned(AfterWork);
    assert_eq!(mavie.situation("2026-12-25 15:00"), Planned(AfterWork));

    mavie.owner("2026-12-25 15:00", SetOff);

    assert_eq!(mavie.situation("2026-12-25 15:00"), OnTheWay);
    // The slot itself changes nothing any more.
    assert_eq!(mavie.situation("2026-12-25 18:45"), OnTheWay);
    assert_eq!(mavie.situation("2026-12-25 19:00"), OnTheWay);
}

#[test]
fn the_second_step_stands_until_the_day_ends_also_at_night() {
    let mut mavie = planned(AfterWork);
    mavie.owner("2026-12-25 19:50", SetOff);

    assert_eq!(mavie.situation("2026-12-25 21:00"), OnTheWay);
    assert_eq!(mavie.situation("2026-12-26 03:59"), OnTheWay);
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn an_undone_check_in_leads_back_to_the_step_it_was_made_from() {
    let mut mavie = planned(Lunch);
    mavie.owner("2026-12-25 13:00", SetOff);
    mavie.owner("2026-12-25 13:10", CheckIn(Movement));
    mavie.owner("2026-12-25 13:11", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 13:11"), OnTheWay);

    let mut mavie = planned(Lunch);
    mavie.owner("2026-12-25 13:10", CheckIn(Movement));
    mavie.owner("2026-12-25 13:11", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 13:11"), GetUp(Lunch));
}

/// What is shown at 13:10 when the owner set off for lunch at 13:00 and did this since.
fn on_the_way_and_then(actions: &[&Action]) -> mavie_rules::Situation {
    let mut mavie = planned(Lunch);
    mavie.owner("2026-12-25 13:00", SetOff);
    for action in actions {
        mavie.owner("2026-12-25 13:10", (*action).clone());
    }
    mavie.situation("2026-12-25 13:10")
}

#[test]
fn another_slot_or_a_skip_ends_the_way_there() {
    assert_eq!(on_the_way_and_then(&[&pick(AfterWork)]), Planned(AfterWork));
    let back = [&pick(AfterWork), &pick(Lunch)];
    assert_eq!(on_the_way_and_then(&back), GetUp(Lunch));

    assert_eq!(on_the_way_and_then(&[&answer(Skip)]), Skipped);
    let taken_back = [&answer(Skip), &TakeBackSkip];
    assert_eq!(on_the_way_and_then(&taken_back), Question);
}

#[test]
fn what_changes_nothing_leaves_the_owner_on_the_way() {
    assert_eq!(on_the_way_and_then(&[&SetOff]), OnTheWay);
    assert_eq!(on_the_way_and_then(&[&pick(Lunch)]), OnTheWay);

    let mut unanswered = Mavie::new();
    unanswered.owner("2026-12-25 18:50", SetOff);
    unanswered.owner("2026-12-25 18:51", pick(AfterWork));
    assert_eq!(unanswered.situation("2026-12-25 18:51"), OnTheWay);
}

#[test]
fn an_office_day_only_matters_more_than_the_way_there() {
    let office = &set_day("2026-12-25", Office);
    let home = &set_day("2026-12-25", Home);

    assert_eq!(on_the_way_and_then(&[office]), OfficeDay);
    assert_eq!(on_the_way_and_then(&[office, home]), OnTheWay);
}

#[test]
fn setting_off_after_a_skip_takes_it_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 12:50", answer(Skip));

    // From another device, whose screen still had the first step.
    mavie.owner("2026-12-25 12:51", SetOff);

    assert_eq!(mavie.situation("2026-12-25 12:51"), OnTheWay);
}

#[test]
fn the_way_there_belongs_to_its_day_wherever_the_phone_is() {
    let mut mavie = planned(AfterWork);
    mavie.owner("2026-12-25 18:50", SetOff);

    // The same evening, but already the next day there.
    mavie.travel_to("Asia/Tokyo");

    assert_eq!(mavie.situation("2026-12-26 07:00"), Question);
}

#[test]
fn a_fresh_screen_tells_whether_setting_off_was_saved() {
    let mut mavie = planned(AfterWork);
    let tapped = mavie.now("2026-12-25 18:50");
    assert!(mavie.screen("2026-12-25 18:51").lacks(&SetOff, &tapped));

    mavie.owner("2026-12-25 18:50", SetOff);

    assert!(!mavie.screen("2026-12-25 18:51").lacks(&SetOff, &tapped));
    // Another day's screen proves nothing.
    assert!(!mavie.screen("2026-12-26 09:00").lacks(&SetOff, &tapped));
}

#[test]
fn the_screen_of_an_older_backend_is_never_on_the_way() {
    let mut mavie = planned(Lunch);
    mavie.owner("2026-12-25 13:00", SetOff);
    let mut older = serde_json::to_value(mavie.screen("2026-12-25 13:10")).unwrap();
    older.as_object_mut().unwrap().remove("set_off").unwrap();
    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(
        older.situation(&mavie.now("2026-12-25 13:10")),
        GetUp(Lunch)
    );
}
