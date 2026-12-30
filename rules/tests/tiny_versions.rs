//! The Tiny Version: which of the owner's tiny Routines Mavie suggests in a Comeback, what stands
//! below it, and what the pushes say about it.

use crate::common;

use common::{Mavie, finish, go_until, moving_at, set_day, start_with};
use mavie_rules::{
    Action::{CheckIn, DeleteRoutine, Set, UndoCheckIn, UndoWorkout, WriteRoutine},
    Amount::{Minutes, Repetitions},
    DayKind::Home as HomeDay,
    Event::AppOpened,
    Exercise::{self, LegPress, Plank, PushUp, Treadmill as OnTreadmill, Walk},
    Habit::Movement,
    Message::{self, NudgeComeback},
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    Routine, RoutineChange, RoutineExercise, RoutineId, Setting, Situation,
    Suggestion::{self, Anything},
    TenMinutes, WorkoutId,
};

// The 24th is a Thursday, and nobody checks in from Friday the 25th on. So there is a Comeback on
// the Home Days from Tuesday the 29th on: that day, and Friday the 1st to Sunday the 3rd.
const COMEBACKS: [&str; 5] = [
    "2026-12-29",
    "2027-01-01",
    "2027-01-02",
    "2027-01-03",
    "2027-01-05",
];

/// A Routine of ten minutes or ten repetitions of each, called "1" for the id 1.
fn routine(id: u64, is_tiny: bool, exercises: &[Exercise]) -> Routine {
    let exercises = exercises.iter().map(|exercise| RoutineExercise {
        amount: exercise.amount(),
        exercise: exercise.clone(),
    });
    Routine {
        id: RoutineId(id),
        name: id.to_string(),
        exercises: exercises.collect(),
        is_tiny,
    }
}

fn tiny(id: u64, exercises: &[Exercise]) -> Routine {
    routine(id, true, exercises)
}

/// Mavie since the 24th, with only these Routines, for an owner who moves at these places.
fn with(choice: &[MovementPlace], routines: &[Routine]) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.choose_places("2026-12-24 09:00", choice);
    mavie.store("workout_plan", serde_json::to_value(routines).unwrap());
    mavie
}

fn add(mavie: &mut Mavie, at: &str, routine: &Routine) {
    let change = RoutineChange {
        before: None,
        after: routine.clone(),
    };
    mavie.owner(at, WriteRoutine(change));
}

/// What stands first, and the names of all below it.
fn offered(mavie: &Mavie, at: &str) -> (String, Vec<String>) {
    let screen = mavie.screen(at);
    let first = match screen.suggestion() {
        Suggestion::Routine(routine) => routine.name,
        other => format!("{other:?}"),
    };
    let others = screen.other_routines().into_iter();
    (first, others.map(|it| it.name.clone()).collect())
}

fn first(mavie: &Mavie, at: &str) -> String {
    offered(mavie, at).0
}

// What stands in the sheet

#[test]
fn a_comeback_begins_with_the_tiny_one_and_any_other_day_with_the_next() {
    let plan = [
        tiny(1, &[OnTreadmill]),
        routine(2, false, &[LegPress]),
        tiny(3, &[LegPress]),
        routine(4, false, &[Plank]),
        routine(5, false, &[Plank]),
    ];
    let mut mavie = with(&[Gym, Treadmill], &plan);
    mavie.owner("2026-12-24 10:00", start_with(1, &plan[1]));
    mavie.owner("2026-12-24 10:30", finish(1, "2026-12-24"));

    let of = |first: &str, others: [&str; 4]| (first.to_owned(), others.map(str::to_owned).into());
    let on_other_days = of("4", ["2", "5", "1", "3"]);
    assert_eq!(offered(&mavie, "2026-12-25 11:00"), on_other_days);
    // An Office Day in a Lapse has no Comeback.
    assert_eq!(offered(&mavie, "2026-12-28 11:00"), on_other_days);
    let in_comeback = of("1", ["4", "2", "5", "3"]);
    assert_eq!(offered(&mavie, "2026-12-29 11:00"), in_comeback);
    // Also at night, whatever the owner said about the day.
    assert_eq!(offered(&mavie, "2026-12-29 23:30"), in_comeback);

    // A check-in ends it, and undoing one brings it back.
    mavie.owner("2026-12-29 12:00", CheckIn(Movement));
    assert_eq!(offered(&mavie, "2026-12-29 12:00"), on_other_days);
    mavie.owner("2026-12-29 12:01", UndoCheckIn(Movement));
    assert_eq!(offered(&mavie, "2026-12-29 12:01"), in_comeback);
}

#[test]
fn a_tiny_one_leaves_the_turn_alone_and_counts_as_any_other_with_nothing_tracked() {
    let plan = [
        tiny(1, &[OnTreadmill]),
        routine(2, false, &[LegPress]),
        routine(3, false, &[LegPress]),
    ];
    let mut mavie = with(&[Treadmill], &plan);
    let next = |mavie: &Mavie| {
        let screen = mavie.screen("2026-12-29 13:00");
        screen.next_routine().unwrap().name.clone()
    };
    assert_eq!(next(&mavie), "2");

    mavie.owner("2026-12-29 11:00", start_with(1, &plan[0]));
    assert_eq!(next(&mavie), "2");
    assert_eq!(mavie.situation("2026-12-29 11:01"), Situation::Workout);
    mavie.owner("2026-12-29 11:10", finish(1, "2026-12-29"));

    assert_eq!(next(&mavie), "2");
    let screen = mavie.screen("2026-12-29 11:10");
    assert!(screen.checked_in);
    assert!(screen.todays_celebration().is_some());
    assert_eq!(screen.flowers(), [true, false, false]);
    assert_eq!(mavie.situation("2027-01-01 11:00"), Situation::Question);
}

#[test]
fn without_a_tiny_one_a_comeback_suggests_ten_minutes_and_the_next_stands_below() {
    let next = routine(2, false, &[LegPress]);
    let mavie = with(&[Gym, Treadmill, Home], &[next]);
    let screen = mavie.screen("2026-12-29 11:00");
    let expected = Suggestion::TenMinutes(TenMinutes::EpisodeOrAtHome);
    assert_eq!(screen.suggestion(), expected);
    assert_eq!(offered(&mavie, "2026-12-29 11:00").1, ["2"]);

    // On any other day without one that takes turns, there is nothing to name.
    let none = with(&[Gym], &[tiny(1, &[LegPress])]);
    let screen = none.screen("2026-12-25 11:00");
    assert_eq!(screen.suggestion(), Anything);
    assert_eq!(offered(&none, "2026-12-25 11:00").1, ["1"]);
}

// Which one it is

#[test]
fn only_one_whose_every_exercise_fits_a_ticked_place_is_suggested() {
    let own = Exercise::Own("Dança".to_owned());
    let nothing = "TenMinutes";
    for (choice, exercises, expected) in [
        (&[Treadmill][..], &[OnTreadmill][..], "1"),
        // The gym has none, as far as Mavie knows.
        (&[Gym, Home, Outside], &[OnTreadmill], nothing),
        (&[Home], &[PushUp, Plank], "1"),
        (&[Home], &[PushUp, LegPress], nothing),
        // Each can have a place of its own.
        (&[Home, Treadmill], &[PushUp, OnTreadmill], "1"),
        (&[Home], &[PushUp, OnTreadmill], nothing),
        (&[Outside], &[own, Walk], "1"),
    ] {
        let mavie = with(choice, &[tiny(1, exercises)]);
        let first = first(&mavie, "2026-12-29 11:00");
        assert!(first.starts_with(expected), "{first}: {exercises:?}");
    }
}

#[test]
fn several_take_turns_by_day_without_those_that_do_not_fit() {
    let plan = [
        tiny(1, &[OnTreadmill]),
        tiny(2, &[Walk]),
        routine(3, false, &[Plank]),
        tiny(4, &[LegPress]),
        tiny(5, &[Plank]),
    ];
    let mut mavie = with(&[Gym, Treadmill], &plan);
    let mut seen = Vec::new();
    for day in COMEBACKS {
        // Each day of its own, whatever happens on the days between.
        mavie.event(&format!("{day} 11:00"), AppOpened);
        seen.push(first(&mavie, &format!("{day} 11:00")));
    }
    assert_eq!(seen, ["1", "4", "5", "1", "4"]);
}

#[test]
fn it_stays_all_day_whatever_changes_in_the_plan() {
    let plan = [
        tiny(1, &[OnTreadmill]),
        tiny(2, &[Plank]),
        tiny(3, &[Plank]),
    ];
    let mut mavie = with(&[Gym, Treadmill], &plan);
    mavie.event("2026-12-29 11:00", AppOpened);
    // On the second day, so that it isn't simply the first.
    for at in ["2027-01-01 05:00", "2027-01-01 11:00", "2027-01-02 03:59"] {
        assert_eq!(first(&mavie, at), "2", "{at}");
    }

    let at = "2027-01-01 12:00";
    add(&mut mavie, at, &tiny(4, &[Plank]));
    assert_eq!(first(&mavie, at), "2");
    mavie.owner(at, DeleteRoutine(plan[0].clone()));
    assert_eq!(first(&mavie, at), "2");
    mavie.owner(at, start_with(1, &plan[2]));
    mavie.owner(at, finish(1, "2027-01-01"));
    mavie.owner(at, UndoWorkout(WorkoutId(1)));
    assert_eq!(first(&mavie, at), "2");

    // Only once it is gone itself another one comes, and that one stays then.
    mavie.owner(at, DeleteRoutine(plan[1].clone()));
    assert_eq!(first(&mavie, at), "3");
    assert_eq!(first(&mavie, "2027-01-01 20:00"), "3");
}

#[test]
fn a_place_switched_off_takes_its_routine_along_at_once() {
    let mut mavie = moving_at(&[Treadmill, Home]);
    let at = "2026-12-29 11:00";
    assert_eq!(first(&mavie, at), "10 min de esteira");

    let place = Treadmill;
    let is_on = false;
    mavie.owner(at, Set(Setting::MovementPlace { place, is_on }));

    let expected = Suggestion::TenMinutes(TenMinutes::AtHome);
    assert_eq!(mavie.screen(at).suggestion(), expected);
}

#[test]
fn nothing_but_a_comeback_takes_a_turn() {
    let plan = [tiny(1, &[Plank]), tiny(2, &[Plank])];
    let mut mavie = with(&[Gym], &plan);
    for at in ["2026-12-25 11:00", "2026-12-26 11:00", "2026-12-28 11:00"] {
        mavie.event(at, AppOpened);
    }
    assert_eq!(first(&mavie, "2026-12-29 11:00"), "1");
}

#[test]
fn the_vacation_and_the_day_back_begin_as_any_other_day() {
    let plan = [tiny(1, &[Plank]), routine(2, false, &[Plank])];
    let mut mavie = with(&[Gym], &plan);
    mavie.owner("2026-12-29 11:00", go_until("2027-01-02"));
    for at in ["2026-12-29 11:00", "2027-01-01 11:00", "2027-01-02 11:00"] {
        assert_eq!(first(&mavie, at), "2", "{at}");
    }
}

// What the pushes say

/// The wordings of those of a Comeback, on days on which nothing is answered.
fn said(mavie: &mut Mavie, message: Message) -> Vec<u8> {
    let mut wordings = Vec::new();
    for day in COMEBACKS {
        let opened = mavie.event(&format!("{day} 09:00"), AppOpened);
        let sent = mavie.alarms_until(&format!("{day} 23:59"), opened.next_wake);
        let sent = sent.into_iter().map(|(_, push)| push);
        wordings.extend(sent.filter(|it| it.message == message).map(|it| it.wording));
    }
    wordings.sort_unstable();
    wordings.dedup();
    wordings
}

#[test]
fn a_push_of_a_comeback_names_only_what_the_suggestion_is() {
    let all = &MovementPlace::ALL;
    let mut thirty = tiny(1, &[OnTreadmill]);
    thirty.exercises[0].amount = Minutes(30);
    let mut sets = tiny(1, &[PushUp]);
    sets.exercises[0].amount = Repetitions {
        sets: 1,
        repetitions: 10,
    };
    let own = Exercise::Own("Natação".to_owned());
    for (choice, routines, in_push, in_nudges) in [
        // 2 and 3 name the treadmill and an episode there, 1 an episode or ten minutes.
        (
            &all[..],
            vec![tiny(1, &[OnTreadmill])],
            &[1, 2, 4][..],
            &[1, 3, 4, 5][..],
        ),
        (all, vec![thirty], &[1, 2, 4], &[3, 4, 5]),
        // 3 and 2 name ten minutes at home, 5 and 6 a walk.
        (all, vec![sets], &[1, 4], &[4, 5]),
        (all, vec![tiny(1, &[Walk])], &[1, 3, 4, 5], &[2, 4, 5, 6]),
        (&[Home], vec![tiny(1, &[Walk])], &[1, 3, 4], &[2, 4, 5]),
        (&[Outside], vec![tiny(1, &[Walk])], &[1, 4, 5], &[4, 5, 6]),
        // Nobody knows where the owner does that.
        (all, vec![tiny(1, &[own])], &[1, 4], &[4, 5]),
        // The sentence names no more than two places.
        (all, vec![], &[1, 2, 3, 4], &[1, 2, 3, 4, 5]),
        (&[Gym], vec![], &[1, 4], &[4, 5]),
    ] {
        let mut mavie = with(choice, &routines);
        let mut for_nudges = mavie.clone();
        let what = format!("{choice:?} {routines:?}");
        assert_eq!(said(&mut mavie, Message::Comeback), in_push, "{what}");
        assert_eq!(said(&mut for_nudges, NudgeComeback), in_nudges, "{what}");
    }
}

#[test]
fn an_office_day_that_becomes_a_home_day_has_one_too() {
    let mut mavie = with(&[Gym], &[tiny(1, &[Plank])]);
    let at = "2026-12-28 11:00";
    assert_eq!(first(&mavie, at), "Anything");
    mavie.owner(at, set_day("2026-12-28", HomeDay));
    assert_eq!(first(&mavie, at), "1");
}
