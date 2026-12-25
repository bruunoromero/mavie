//! On a Home Day Mavie asks when the owner will move. One tap answers, and the answer can
//! change until Mavie sleeps.

mod common;

use common::{Mavie, answer, pick, set_day};
use jiff::civil::time;
use mavie_rules::{
    Action::{CheckIn, StartTestWeek, TakeBackSkip, UndoCheckIn},
    Answer::{Skip, Slot},
    DayKind::{Home, Office},
    Habit::Movement,
    MovementSlot::{self, AfterWork, BeforeWork, Lunch},
    Situation::{GetUp, HomeDay, Night, OfficeDay, Planned, Question, Skipped, Started},
};

// The 25th is a Friday, a Home Day.

fn offered(mavie: &Mavie, local_time: &str) -> Vec<MovementSlot> {
    mavie.screen(local_time).slots_left(&mavie.now(local_time))
}

#[test]
fn a_home_day_asks_from_the_morning_on() {
    let mavie = Mavie::new();

    assert_eq!(mavie.situation("2026-12-25 04:59"), Night);
    assert_eq!(mavie.situation("2026-12-25 05:00"), Question);
    assert_eq!(mavie.situation("2026-12-25 18:44"), Question);
}

#[test]
fn the_choices_start_at_eleven_one_and_seven() {
    let mavie = Mavie::new();
    let slots = offered(&mavie, "2026-12-25 09:00");

    assert_eq!(slots, [BeforeWork, Lunch, AfterWork]);
    let screen = mavie.screen("2026-12-25 09:00");
    let starts: Vec<_> = slots.into_iter().map(|slot| screen.starts(slot)).collect();
    assert_eq!(
        starts,
        [time(11, 0, 0, 0), time(13, 0, 0, 0), time(19, 0, 0, 0)]
    );
}

#[test]
fn a_slot_is_past_once_its_start_has_come() {
    let mavie = Mavie::new();

    assert_eq!(offered(&mavie, "2026-12-25 10:59:59").len(), 3);
    assert_eq!(offered(&mavie, "2026-12-25 11:00"), [Lunch, AfterWork]);
    assert_eq!(offered(&mavie, "2026-12-25 13:00"), [AfterWork]);
    assert_eq!(offered(&mavie, "2026-12-25 19:00"), []);
    // Still the same day for the owner.
    assert_eq!(offered(&mavie, "2026-12-26 00:30"), []);
}

#[test]
fn without_a_slot_left_there_is_no_question() {
    assert_eq!(Mavie::new().situation("2026-12-25 19:00"), GetUp(AfterWork));

    // An Office Day until then, so no slot stands without an answer either.
    let day = "2026-12-28";
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-28 19:00", set_day(day, Home));
    assert_eq!(mavie.situation("2026-12-28 19:00"), HomeDay);
}

#[test]
fn an_office_day_never_asks() {
    let mut mavie = Mavie::new();
    for at in ["05:00", "10:30", "12:00", "19:30"] {
        assert_eq!(mavie.situation(&format!("2026-12-24 {at}")), OfficeDay);
    }

    let day = "2026-12-25";
    mavie.owner("2026-12-25 09:00", set_day(day, Office));
    assert_eq!(mavie.situation("2026-12-25 09:00"), OfficeDay);

    mavie.owner("2026-12-25 09:01", set_day(day, Home));
    assert_eq!(mavie.situation("2026-12-25 09:01"), Question);
}

#[test]
fn a_chosen_slot_leaves_nothing_to_do_until_its_first_nudge() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));

    assert_eq!(mavie.situation("2026-12-25 09:00"), Planned(Lunch));
    assert_eq!(mavie.situation("2026-12-25 12:44:59"), Planned(Lunch));
    assert_eq!(mavie.situation("2026-12-25 12:45"), GetUp(Lunch));
    assert_eq!(mavie.situation("2026-12-25 19:59"), GetUp(Lunch));
    assert_eq!(mavie.situation("2026-12-25 20:00"), Night);
}

#[test]
fn the_slot_can_change_before_and_after_it_came() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(BeforeWork));

    mavie.owner("2026-12-25 10:00", pick(Lunch));
    assert_eq!(mavie.situation("2026-12-25 10:00"), Planned(Lunch));

    mavie.owner("2026-12-25 13:20", pick(AfterWork));
    assert_eq!(mavie.situation("2026-12-25 13:20"), Planned(AfterWork));
}

#[test]
fn a_slot_tapped_just_before_it_came_still_counts() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:00:01", pick(BeforeWork));

    assert_eq!(mavie.situation("2026-12-25 11:00:01"), GetUp(BeforeWork));
}

#[test]
fn not_today_is_a_conscious_skip_that_can_be_taken_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.owner("2026-12-25 09:30", answer(Skip));

    assert_eq!(mavie.situation("2026-12-25 09:30"), Skipped);
    assert_eq!(mavie.situation("2026-12-25 19:30"), Skipped);

    mavie.owner("2026-12-25 10:00", TakeBackSkip);
    assert_eq!(mavie.situation("2026-12-25 10:00"), Question);
    assert_eq!(mavie.situation("2026-12-25 19:00"), GetUp(AfterWork));
}

#[test]
fn after_a_skip_is_taken_back_the_slot_that_stands_is_still_ahead() {
    // The Usual Slot is before work.
    let taken_back = |at: &str| {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-22 09:00", pick(BeforeWork));
        mavie.owner("2026-12-25 09:00", pick(AfterWork));
        mavie.owner("2026-12-25 09:30", answer(Skip));
        let outcome = mavie.owner(at, TakeBackSkip);
        // Repeated later, it changes nothing.
        mavie.owner("2026-12-25 19:30", TakeBackSkip);
        (mavie, outcome)
    };
    for (at, situation, slot) in [
        ("2026-12-25 10:00", Question, Some(BeforeWork)),
        ("2026-12-25 12:00", Question, Some(Lunch)),
        ("2026-12-25 15:00", Question, Some(AfterWork)),
        ("2026-12-25 19:10", HomeDay, None),
    ] {
        let (mavie, _) = taken_back(at);
        assert_eq!(mavie.situation(at), situation, "at {at}");
        assert_eq!(mavie.screen(at).unanswered_slot, slot, "at {at}");
    }

    // The next day goes by the Usual Slot as ever.
    let (mut mavie, outcome) = taken_back("2026-12-25 15:00");
    let next_day = mavie.screen("2026-12-26 09:00").unanswered_slot;
    assert_eq!(next_day, Some(BeforeWork));
    assert_eq!(mavie.nudges_of("2026-12-25", outcome).len(), 4);

    // Nor does the later of two reasons lose against the other.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", pick(BeforeWork));
    mavie.owner("2026-12-28 11:30", set_day("2026-12-28", Home));
    mavie.owner("2026-12-28 12:00", answer(Skip));
    mavie.owner("2026-12-28 14:00", TakeBackSkip);
    let screen = mavie.screen("2026-12-28 14:00");
    assert_eq!(screen.unanswered_slot, Some(AfterWork));
}

#[test]
fn repeating_an_answer_or_taking_back_a_skip_twice_is_harmless() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", answer(Skip));
    mavie.owner("2026-12-25 09:00", answer(Skip));
    assert_eq!(mavie.situation("2026-12-25 09:00"), Skipped);

    mavie.owner("2026-12-25 09:01", TakeBackSkip);
    mavie.owner("2026-12-25 09:02", pick(Lunch));
    mavie.owner("2026-12-25 09:02", pick(Lunch));
    mavie.owner("2026-12-25 09:03", TakeBackSkip);

    assert_eq!(mavie.situation("2026-12-25 09:03"), Planned(Lunch));
}

#[test]
fn an_answer_is_about_one_day_from_four_to_four() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", answer(Skip));

    assert_eq!(mavie.screen("2026-12-26 03:59").answer, Some(Skip));
    assert_eq!(mavie.screen("2026-12-26 04:00").answer, None);
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn an_answer_survives_a_trip_to_the_office_and_back() {
    let mut mavie = Mavie::new();
    let day = "2026-12-25";
    mavie.owner("2026-12-25 09:00", pick(AfterWork));

    mavie.owner("2026-12-25 09:10", set_day(day, Office));
    assert_eq!(mavie.situation("2026-12-25 09:10"), OfficeDay);

    mavie.owner("2026-12-25 09:20", set_day(day, Home));
    assert_eq!(mavie.situation("2026-12-25 09:20"), Planned(AfterWork));
}

#[test]
fn a_check_in_wins_over_every_answer_and_leaves_it_as_it_was() {
    for (given, then) in [
        (None, Question),
        (Some(Slot(AfterWork)), Planned(AfterWork)),
        (Some(Skip), Skipped),
    ] {
        let mut mavie = Mavie::new();
        if let Some(given) = given {
            mavie.owner("2026-12-25 09:00", answer(given));
        }

        mavie.owner("2026-12-25 10:00", CheckIn(Movement));
        assert_eq!(mavie.situation("2026-12-25 10:00"), Started);

        mavie.owner("2026-12-25 10:01", UndoCheckIn(Movement));
        assert_eq!(mavie.situation("2026-12-25 10:01"), then);
    }
}

#[test]
fn slots_follow_the_phone_when_the_owner_travels() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 12:00", pick(Lunch));

    // The same moment.
    mavie.travel_to("Europe/Lisbon");

    assert_eq!(mavie.situation("2026-12-25 15:00"), GetUp(Lunch));
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_answer_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-25 09:00");
    let lunch = pick(Lunch);
    assert!(mavie.screen("2026-12-25 09:01").lacks(&lunch, &tapped));
    assert!(
        !mavie
            .screen("2026-12-25 09:01")
            .lacks(&TakeBackSkip, &tapped)
    );

    mavie.owner("2026-12-25 09:00", lunch.clone());
    let after = mavie.screen("2026-12-25 09:01");
    assert!(!after.lacks(&lunch, &tapped));
    assert!(after.lacks(&pick(AfterWork), &tapped));
    assert!(after.lacks(&answer(Skip), &tapped));
    assert!(!mavie.screen("2026-12-26 04:00").lacks(&lunch, &tapped));

    mavie.owner("2026-12-25 09:02", answer(Skip));
    assert!(
        mavie
            .screen("2026-12-25 09:03")
            .lacks(&TakeBackSkip, &tapped)
    );
}

#[test]
fn answering_leaves_the_wake_time_of_a_running_test_week_alone() {
    let mut mavie = Mavie::new();
    let before = mavie.owner("2026-12-24 20:00", StartTestWeek).next_wake;
    assert!(before.is_some());

    for action in [pick(Lunch), answer(Skip), TakeBackSkip] {
        assert_eq!(mavie.owner("2026-12-24 20:01", action).next_wake, before);
    }
}

#[test]
fn a_state_from_before_the_question_is_simply_unanswered() {
    let older = r#"{"check_ins":[],"days":{"2026-12-24":"home"}}"#;

    assert_eq!(Mavie::stored(older).situation("2026-12-24 09:00"), Question);
}
