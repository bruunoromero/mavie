//! "Something smaller", in place of the way there, and the way back from it. What Mavie suggests
//! then is in `movement_places.rs`.

mod common;

use common::{Mavie, answer, pick, set_day, write_fuel};
use mavie_rules::{
    Action::{
        self, CheckIn, Later, Rest, SetOff, Shrink, TakeBackShrink, TakeBackSkip, UndoCheckIn,
    },
    Answer::Skip,
    DayKind::{Home, Office},
    Event::AlarmFired,
    Habit::Movement,
    Message::{
        self, NudgeAfter, NudgeBefore, NudgeFirst, NudgeLast, NudgeOnTheWay, NudgeTinyVersion,
    },
    MovementSlot::{AfterWork, Lunch},
    Situation::{
        self, GetUp, OfficeDay, OnTheWay, Planned, Question, Resting, Skipped, Started, Tiny,
    },
};

// The 25th is a Friday, a Home Day.

/// Mavie at 13:00 on that day, at the first step for lunch.
fn at_the_first_step() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie
}

/// What is shown at 13:10 when the owner chose something smaller at 13:00 and did this since.
fn tiny_and_then(actions: &[&Action]) -> Situation {
    let mut mavie = at_the_first_step();
    mavie.owner("2026-12-25 13:00", Shrink);
    for action in actions {
        mavie.owner("2026-12-25 13:10", (*action).clone());
    }
    mavie.situation("2026-12-25 13:10")
}

#[test]
fn it_follows_from_both_steps_and_then_only_needs_the_check_in() {
    for was_on_the_way in [false, true] {
        let mut mavie = at_the_first_step();
        if was_on_the_way {
            mavie.owner("2026-12-25 12:58", SetOff);
        }

        mavie.owner("2026-12-25 13:00", Shrink);
        assert_eq!(mavie.situation("2026-12-25 13:00"), Tiny);
        assert!(!mavie.screen("2026-12-25 13:00").checked_in);

        mavie.owner("2026-12-25 13:05", CheckIn(Movement));
        assert_eq!(mavie.situation("2026-12-25 13:05"), Started);
    }
}

#[test]
fn it_counts_exactly_like_a_full_session() {
    let checked_in = |step: Action| {
        let mut mavie = at_the_first_step();
        mavie.owner("2026-12-25 13:00", step);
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

    let full = checked_in(SetOff);

    assert_eq!(full.1, [true, false, false]);
    assert_eq!(checked_in(Shrink), full);
}

#[test]
fn the_step_stands_until_the_day_ends_also_at_night() {
    let mut mavie = at_the_first_step();
    mavie.owner("2026-12-25 13:00", Shrink);

    for later in ["2026-12-25 19:00", "2026-12-25 22:00", "2026-12-26 03:59"] {
        assert_eq!(mavie.situation(later), Tiny, "at {later}");
    }
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn what_ends_the_way_there_ends_it_too() {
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
        (&[&SetOff], OnTheWay),
        // These only cover it.
        (&[&Rest], Resting),
        (&[&Rest, &TakeBackSkip], Tiny),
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
    for skip in [answer(Skip), Rest] {
        let mut mavie = at_the_first_step();
        mavie.owner("2026-12-25 12:50", skip);

        mavie.owner("2026-12-25 12:51", Shrink);

        assert_eq!(mavie.situation("2026-12-25 12:51"), Tiny);
    }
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
fn nudges_wait_ten_minutes_as_on_the_way_but_ask_about_starting() {
    let sent = nudges_after(&mut at_the_first_step(), "12:50", Shrink);
    assert_eq!(sent, at(&["13:00", "13:10", "13:20"], NudgeTinyVersion));
}

#[test]
fn a_change_of_mind_gives_time_again_but_a_repeated_tap_does_not() {
    let shrunk = || {
        let mut mavie = at_the_first_step();
        mavie.owner("2026-12-25 12:50", Shrink);
        mavie
    };

    let again = nudges_after(&mut shrunk(), "12:54", Shrink);
    assert_eq!(again, at(&["13:00", "13:10", "13:20"], NudgeTinyVersion));
    let full = nudges_after(&mut shrunk(), "12:54", SetOff);
    assert_eq!(full, at(&["13:04", "13:14", "13:24"], NudgeOnTheWay));
    let done = nudges_after(&mut shrunk(), "12:54", CheckIn(Movement));
    assert_eq!(done, []);
}

/// The same after the first nudge went out.
fn called() -> Mavie {
    let mut mavie = at_the_first_step();
    let sent = mavie.event("2026-12-25 12:45", AlarmFired).pushes;
    assert_eq!(sent[0].message, NudgeFirst);
    mavie
}

/// Mavie who then suggested something smaller at 12:50, from the second step if `set_off`, which
/// the owner reached at 12:46.
fn shrunk(set_off: bool) -> Mavie {
    let mut mavie = called();
    if set_off {
        mavie.owner("2026-12-25 12:46", SetOff);
    }
    mavie.owner("2026-12-25 12:50", Shrink);
    mavie
}

#[test]
fn it_can_be_taken_back_to_the_step_from_which_it_came() {
    for (set_off, step) in [(false, GetUp(Lunch)), (true, OnTheWay)] {
        let mut mavie = shrunk(set_off);
        // Twice, as when a request is repeated.
        for _ in 0..2 {
            mavie.owner("2026-12-25 12:51", TakeBackShrink);
            assert_eq!(mavie.situation("2026-12-25 12:51"), step);
        }

        // Also after it was asked for twice, and as often as the owner likes.
        mavie.owner("2026-12-25 12:52", Shrink);
        mavie.owner("2026-12-25 12:53", Shrink);
        assert_eq!(mavie.situation("2026-12-25 12:53"), Tiny);
        mavie.owner("2026-12-25 12:54", TakeBackShrink);
        assert_eq!(mavie.situation("2026-12-25 12:54"), step);
    }
}

#[test]
fn whoever_wanted_to_go_early_or_had_said_later_is_back_there_too() {
    let mut early = at_the_first_step();
    early.owner("2026-12-25 10:00", SetOff);
    early.owner("2026-12-25 10:01", Shrink);
    early.owner("2026-12-25 10:02", TakeBackShrink);
    assert_eq!(early.situation("2026-12-25 10:02"), OnTheWay);

    let mut later = at_the_first_step();
    later.owner("2026-12-25 12:50", Later);
    later.owner("2026-12-25 13:21", Shrink);
    later.owner("2026-12-25 13:22", TakeBackShrink);
    assert_eq!(later.situation("2026-12-25 13:22"), GetUp(Lunch));
}

#[test]
fn the_nudges_still_to_come_go_by_the_step_before_again() {
    // As if nothing had been.
    let straight = nudges_after(&mut called(), "12:52", pick(Lunch));
    let expected = [
        ("12:55", NudgeBefore),
        ("13:05", NudgeAfter),
        ("13:15", NudgeLast),
    ];
    assert_eq!(straight, expected.map(|(at, it)| (at.to_owned(), it)));
    let back = nudges_after(&mut shrunk(false), "12:52", TakeBackShrink);
    assert_eq!(back, straight);

    // Ten minutes after setting off, not after coming back.
    let back = nudges_after(&mut shrunk(true), "12:52", TakeBackShrink);
    assert_eq!(back, at(&["12:56", "13:06", "13:16"], NudgeOnTheWay));

    // One that went out meanwhile stays behind.
    let mut mavie = shrunk(false);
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
    let mut mavie = shrunk(true);
    mavie.owner("2026-12-25 12:55", CheckIn(Movement));
    mavie.owner("2026-12-25 12:56", TakeBackShrink);
    assert_eq!(mavie.situation("2026-12-25 12:56"), Started);
    mavie.owner("2026-12-25 12:57", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2026-12-25 12:57"), Tiny);

    assert_eq!(tiny_and_then(&[&SetOff, &TakeBackShrink]), OnTheWay);
    assert_eq!(tiny_and_then(&[&answer(Skip), &TakeBackShrink]), Skipped);
    // Yesterday's, tapped on a screen from before the day ended.
    let mut mavie = shrunk(false);
    mavie.owner("2026-12-26 09:00", TakeBackShrink);
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn a_fresh_screen_tells_whether_it_was_saved_or_taken_back() {
    let mut mavie = at_the_first_step();
    let tapped = mavie.now("2026-12-25 13:00");
    let lacks = |mavie: &Mavie, action| {
        let fresh = mavie.screen("2026-12-25 13:01");
        fresh.lacks(&action, &tapped)
    };
    mavie.owner("2026-12-25 12:59", SetOff);
    assert!(lacks(&mavie, Shrink));
    assert!(!lacks(&mavie, TakeBackShrink));

    mavie.owner("2026-12-25 13:00", Shrink);

    assert!(!lacks(&mavie, Shrink));
    assert!(lacks(&mavie, SetOff));
    assert!(lacks(&mavie, TakeBackShrink));

    let mut started = mavie.clone();
    started.owner("2026-12-25 13:00", CheckIn(Movement));
    assert!(!lacks(&started, TakeBackShrink));

    mavie.owner("2026-12-25 13:00", Rest);
    assert!(lacks(&mavie, Shrink));
}

#[test]
fn what_was_stored_before_still_loads() {
    let before = |tiny: &str| {
        let set_off = format!(r#"{{"day":"2026-12-25","at":"2026-12-25T15:50:00Z"{tiny}}}"#);
        Mavie::stored(&format!(
            r#"{{"answers":{{"2026-12-25":{{"slot":"lunch"}}}},"set_off":{set_off}}}"#
        ))
    };
    for on_the_way in ["", r#","tiny":null"#] {
        assert_eq!(before(on_the_way).situation("2026-12-25 13:10"), OnTheWay);
    }
    // There once were four to choose from.
    for name in ["treadmill_episode", "at_home", "walk_outside", "at_gym"] {
        let mut mavie = before(&format!(r#","tiny":"{name}""#));
        assert_eq!(mavie.situation("2026-12-25 13:10"), Tiny, "{name}");
        mavie.owner("2026-12-25 13:10", TakeBackShrink);
        assert_eq!(mavie.situation("2026-12-25 13:10"), GetUp(Lunch));
    }
}
