//! "Something smaller", and the way back from it. What Mavie suggests
//! then is in `movement_places.rs`.

use crate::common;

use common::{Mavie, answer, pick, set_day, write_fuel};
use mavie_rules::{
    Action::{self, CheckIn, Later, Shrink, TakeBackShrink, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::AlarmFired,
    Habit::Movement,
    Message::{self, NudgeAfter, NudgeBefore, NudgeFirst, NudgeLast, NudgeTinyVersion},
    MovementSlot::{AfterWork, Lunch},
    Situation::{self, GetUp, OfficeDay, Planned, Question, Skipped, Started, Tiny},
};

// The 25th is a Friday, a Home Day.

/// Mavie at 13:00 on that day, when it is time for lunch.
fn at_lunch() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie
}

/// What is shown at 13:10 when the owner chose something smaller at 13:00 and did this since.
fn tiny_and_then(actions: &[&Action]) -> Situation {
    let mut mavie = at_lunch();
    mavie.owner("2026-12-25 13:00", Shrink);
    for action in actions {
        mavie.owner("2026-12-25 13:10", (*action).clone());
    }
    mavie.situation("2026-12-25 13:10")
}

#[test]
fn it_only_needs_the_check_in() {
    let mut mavie = at_lunch();

    mavie.owner("2026-12-25 13:00", Shrink);
    assert_eq!(mavie.situation("2026-12-25 13:00"), Tiny);
    assert!(!mavie.screen("2026-12-25 13:00").checked_in);

    mavie.owner("2026-12-25 13:05", CheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 13:05"), Started);
}

#[test]
fn it_counts_exactly_like_a_full_session() {
    let checked_in = |before: &[Action]| {
        let mut mavie = at_lunch();
        for action in before {
            mavie.owner("2026-12-25 13:00", action.clone());
        }
        let after = mavie.owner("2026-12-25 13:05", CheckIn(Movement));
        let screen = mavie.screen("2026-12-25 13:05");
        let nudges = mavie.nudges_of("2026-12-25", after);
        (
            screen.checked_in,
            screen.flowers(),
            screen.todays_celebration(),
            nudges,
        )
    };

    let full = checked_in(&[]);

    assert_eq!(full.1, [true, false, false]);
    assert_eq!(checked_in(&[Shrink]), full);
}

#[test]
fn it_stands_until_the_day_ends_also_at_night() {
    let mut mavie = at_lunch();
    mavie.owner("2026-12-25 13:00", Shrink);

    for later in ["2026-12-25 19:00", "2026-12-25 22:00", "2026-12-26 03:59"] {
        assert_eq!(mavie.situation(later), Tiny, "at {later}");
    }
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn another_slot_a_skip_or_a_later_ends_it() {
    let office = &set_day("2026-12-25", Office);
    let home = &set_day("2026-12-25", Home);
    for (actions, expected) in [
        (&[&pick(AfterWork)][..], Planned(AfterWork)),
        (&[&answer(Skip)], Skipped),
        (&[&answer(Skip), &TakeBackSkip], Question),
        (
            &[&Later, &CheckIn(Movement), &UndoCheckIn(Movement)],
            GetUp(Lunch),
        ),
        // These only cover it.
        (&[office], OfficeDay),
        (&[office, home], Tiny),
        (&[&CheckIn(Movement), &UndoCheckIn(Movement)], Tiny),
        // And these change nothing.
        (&[&pick(Lunch)], Tiny),
        (&[&Shrink], Tiny),
    ] {
        assert_eq!(tiny_and_then(actions), expected, "after {actions:?}");
    }
}

#[test]
fn choosing_one_after_a_skip_takes_it_back() {
    let mut mavie = at_lunch();
    mavie.owner("2026-12-25 12:50", answer(Skip));

    mavie.owner("2026-12-25 12:51", Shrink);

    assert_eq!(mavie.situation("2026-12-25 12:51"), Tiny);
}

#[test]
fn it_has_nothing_to_read() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", write_fuel(1, "Subir a serra"));
    mavie.owner("2026-12-25 12:50", pick(Lunch));
    let now = mavie.now("2026-12-25 12:50");
    assert!(mavie.screen("2026-12-25 12:50").note_of_day(&now).is_some());

    mavie.owner("2026-12-25 12:50", Shrink);

    let screen = mavie.screen("2026-12-25 12:50");
    assert_eq!(screen.note_of_day(&now), None);
}

type Sent = Vec<(String, Message)>;

/// The nudges of Friday that follow once the owner did this, with lunch as the slot.
fn nudges_after(mavie: &mut Mavie, at: &str, action: Action) -> Sent {
    let outcome = mavie.owner(&format!("2026-12-25 {at}"), action);
    mavie.nudges_of("2026-12-25", outcome)
}

fn at(times: &[&str], message: Message) -> Sent {
    let sent = times.iter().map(|at| ((*at).to_owned(), message));
    sent.collect()
}

#[test]
fn nudges_wait_ten_minutes_and_ask_about_starting() {
    let sent = nudges_after(&mut at_lunch(), "12:50", Shrink);
    assert_eq!(sent, at(&["13:00", "13:10", "13:20"], NudgeTinyVersion));
}

#[test]
fn a_repeated_tap_gives_no_more_time_and_a_check_in_ends_them() {
    let shrunk = || {
        let mut mavie = at_lunch();
        mavie.owner("2026-12-25 12:50", Shrink);
        mavie
    };

    let again = nudges_after(&mut shrunk(), "12:54", Shrink);
    assert_eq!(again, at(&["13:00", "13:10", "13:20"], NudgeTinyVersion));
    let done = nudges_after(&mut shrunk(), "12:54", CheckIn(Movement));
    assert_eq!(done, []);
}

/// The same after the first nudge went out.
fn called() -> Mavie {
    let mut mavie = at_lunch();
    let sent = mavie.event("2026-12-25 12:45", AlarmFired).pushes;
    assert_eq!(sent[0].message, NudgeFirst);
    mavie
}

/// Mavie who then suggested something smaller at 12:50.
fn shrunk() -> Mavie {
    let mut mavie = called();
    mavie.owner("2026-12-25 12:50", Shrink);
    mavie
}

#[test]
fn it_can_be_taken_back() {
    let mut mavie = shrunk();
    // Twice, as when a request is repeated.
    for _ in 0..2 {
        mavie.owner("2026-12-25 12:51", TakeBackShrink);
        assert_eq!(mavie.situation("2026-12-25 12:51"), GetUp(Lunch));
    }

    // Also after it was asked for twice, and as often as the owner likes.
    mavie.owner("2026-12-25 12:52", Shrink);
    mavie.owner("2026-12-25 12:53", Shrink);
    assert_eq!(mavie.situation("2026-12-25 12:53"), Tiny);
    mavie.owner("2026-12-25 12:54", TakeBackShrink);
    assert_eq!(mavie.situation("2026-12-25 12:54"), GetUp(Lunch));
}

#[test]
fn whoever_had_said_later_is_back_there_too() {
    let mut mavie = at_lunch();
    mavie.owner("2026-12-25 12:50", Later);
    mavie.owner("2026-12-25 13:21", Shrink);
    mavie.owner("2026-12-25 13:22", TakeBackShrink);
    assert_eq!(mavie.situation("2026-12-25 13:22"), GetUp(Lunch));
}

#[test]
fn the_nudges_still_to_come_go_by_the_slot_again() {
    // As if nothing had been.
    let straight = nudges_after(&mut called(), "12:52", pick(Lunch));
    let expected = [
        ("12:55", NudgeBefore),
        ("13:05", NudgeAfter),
        ("13:15", NudgeLast),
    ];
    assert_eq!(straight, expected.map(|(at, it)| (at.to_owned(), it)));
    let back = nudges_after(&mut shrunk(), "12:52", TakeBackShrink);
    assert_eq!(back, straight);

    // One that went out meanwhile stays behind.
    let mut mavie = shrunk();
    let sent = mavie.event("2026-12-25 13:00", AlarmFired).pushes;
    assert_eq!(sent[0].message, NudgeTinyVersion);
    let back = nudges_after(&mut mavie, "13:02", TakeBackShrink);
    assert_eq!(
        back,
        expected[1..]
            .iter()
            .map(|(at, it)| ((*at).to_owned(), *it))
            .collect::<Sent>()
    );
}

#[test]
fn taking_it_back_does_nothing_after_a_check_in_or_without_one() {
    let mut mavie = shrunk();
    mavie.owner("2026-12-25 12:55", CheckIn(Movement));
    mavie.owner("2026-12-25 12:56", TakeBackShrink);
    assert_eq!(mavie.situation("2026-12-25 12:56"), Started);
    mavie.owner("2026-12-25 12:57", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 12:57"), Tiny);

    assert_eq!(tiny_and_then(&[&answer(Skip), &TakeBackShrink]), Skipped);
    // Yesterday's, tapped on a screen from before the day ended.
    let mut mavie = shrunk();
    mavie.owner("2026-12-26 09:00", TakeBackShrink);
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn a_fresh_screen_tells_whether_it_was_saved_or_taken_back() {
    let mut mavie = at_lunch();
    let tapped = mavie.now("2026-12-25 13:00");
    let lacks = |mavie: &Mavie, action| {
        let fresh = mavie.screen("2026-12-25 13:01");
        fresh.lacks(&action, &tapped)
    };
    assert!(lacks(&mavie, Shrink));
    assert!(!lacks(&mavie, TakeBackShrink));

    mavie.owner("2026-12-25 13:00", Shrink);

    assert!(!lacks(&mavie, Shrink));
    assert!(lacks(&mavie, TakeBackShrink));

    let mut started = mavie.clone();
    started.owner("2026-12-25 13:00", CheckIn(Movement));
    assert!(!lacks(&started, TakeBackShrink));

    mavie.owner("2026-12-25 13:00", answer(Skip));
    assert!(lacks(&mavie, Shrink));
}
