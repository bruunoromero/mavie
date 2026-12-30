//! What makes a day count: Workouts that the owner finished or forgot, more than one a day, and
//! undoing them.

use crate::common;

use common::{
    Mavie, SAO_PAULO, TOKYO, discard, finish, go_until, is_about_another_habit, pick, start,
    start_with,
};
use mavie_rules::{
    Action::{CheckIn, SaveWorkout, UndoCheckIn, UndoWorkout, WriteRoutine},
    Amount::Repetitions,
    Event::AlarmFired,
    Exercise::LegPress,
    Habit::Movement,
    Message, Outcome, Routine, RoutineChange, RoutineExercise, RoutineId, Screen,
    Situation::{self, Moved, Question, Vacation, Workout},
    WorkoutId,
};

// The 25th is a Friday, a Home Day.

fn routine(id: u64) -> Routine {
    let amount = Repetitions {
        sets: 3,
        repetitions: 10,
    };
    let exercise = LegPress;
    Routine {
        id: RoutineId(id),
        name: id.to_string(),
        exercises: vec![RoutineExercise { exercise, amount }],
        is_tiny: false,
    }
}

/// Marks the next set of the running one as done.
fn track(mavie: &mut Mavie, at: &str) -> Outcome {
    let now = mavie.now(at);
    let workout = mavie.screen_at(&now).workout(&now).unwrap().clone();
    let set = workout.current().unwrap().next_set().unwrap();
    mavie.owner(at, SaveWorkout(workout.with_set(set, &now)))
}

/// A Workout with one set done at its start.
fn train(mavie: &mut Mavie, id: u64, at: &str) -> Outcome {
    mavie.owner(at, start_with(id, &routine(id)));
    track(mavie, at)
}

/// Takes back what the screen offers to, and tells whether the owner was asked first.
fn undo(mavie: &mut Mavie, at: &str) -> bool {
    let undo = mavie.screen(at).undo().unwrap();
    mavie.owner(at, undo.action);
    undo.deletes_sets
}

/// What the owner sees of it, by a new screen and by the one that the app kept.
fn seen(mavie: &Mavie, at: &str, kept: &Screen) -> (Situation, Vec<bool>) {
    let now = mavie.now(at);
    let of = |screen: &Screen| {
        assert_eq!(screen.todays_celebration(), None, "{at}");
        (screen.situation(&now), screen.flowers())
    };
    let seen = of(&mavie.screen_at(&now));
    let kept = kept.after_forgotten(&now).unwrap_or_else(|| kept.clone());
    assert_eq!(of(&kept), seen, "{at}");
    seen
}

const NO_FLOWER: [bool; 3] = [false; 3];
const ONE_FLOWER: [bool; 3] = [true, false, false];

// Forgotten

#[test]
fn a_forgotten_one_with_a_set_counts_without_a_word() {
    let mut mavie = Mavie::new();
    // There was a celebration before, which isn't this one's.
    mavie.owner("2026-12-19 11:00", CheckIn(Movement));
    train(&mut mavie, 1, "2026-12-25 14:00");
    let kept = mavie.screen("2026-12-25 14:00");

    assert_eq!(
        seen(&mavie, "2026-12-25 16:59", &kept),
        (Workout, NO_FLOWER.to_vec())
    );
    // Nothing has happened since then, not even an alarm.
    let after = (Moved, ONE_FLOWER.to_vec());
    assert_eq!(seen(&mavie, "2026-12-25 17:00", &kept), after);
    assert_eq!(seen(&mavie, "2026-12-26 03:00", &kept), after);

    let late = mavie.event("2026-12-25 23:30", AlarmFired);
    assert!(late.pushes.iter().all(is_about_another_habit));
    assert_eq!(seen(&mavie, "2026-12-25 23:30", &kept), after);
}

#[test]
fn a_set_that_was_taken_back_makes_nothing_count() {
    let mut mavie = Mavie::new();
    train(&mut mavie, 1, "2026-12-25 14:00");
    let now = mavie.now("2026-12-25 14:30");
    let workout = mavie.screen_at(&now).workout(&now).unwrap().clone();
    let workout = workout.with_set_at(0, None, &now);
    mavie.owner("2026-12-25 14:30", SaveWorkout(workout));
    let kept = mavie.screen("2026-12-25 14:30");

    let after = (Question, NO_FLOWER.to_vec());
    assert_eq!(seen(&mavie, "2026-12-25 17:30", &kept), after);
}

#[test]
fn a_kept_screen_gives_the_turn_back_once_one_without_a_set_is_forgotten() {
    let mut mavie = Mavie::new();
    for id in 1..=3 {
        let change = RoutineChange {
            before: None,
            after: routine(id),
        };
        mavie.owner("2026-12-25 09:00", WriteRoutine(change));
    }
    // Not the one whose turn it was.
    mavie.owner("2026-12-25 14:00", start_with(1, &routine(2)));
    let kept = mavie.screen("2026-12-25 14:00");
    let next = |screen: &Screen| screen.next_routine().unwrap().id;
    assert_eq!(next(&kept), RoutineId(3));

    let now = mavie.now("2026-12-25 17:00");
    let kept = kept.after_forgotten(&now).unwrap();
    assert_eq!(next(&kept), RoutineId(1));
    assert_eq!(kept, mavie.screen_at(&now));
}

#[test]
fn one_that_goes_on_until_the_day_ends_counts_for_that_day() {
    let mut mavie = Mavie::new();
    // The night after Friday.
    train(&mut mavie, 1, "2026-12-26 02:30");
    let kept = mavie.screen("2026-12-26 02:30");
    assert_eq!(
        seen(&mavie, "2026-12-26 03:59", &kept),
        (Workout, NO_FLOWER.to_vec())
    );

    let late = mavie.event("2026-12-26 09:00", AlarmFired);
    assert!(late.pushes.iter().all(is_about_another_habit));
    let next_day = mavie.screen("2026-12-26 09:00");
    assert!(!next_day.checked_in);
    assert_eq!(next_day.flowers(), ONE_FLOWER);
    assert!(mavie.screen("2026-12-26 03:59").checked_in);
}

#[test]
fn a_forgotten_one_counts_for_the_day_of_its_start_in_another_time_zone() {
    let mut mavie = Mavie::new();
    train(&mut mavie, 1, "2026-12-25 22:00");
    let kept = mavie.screen("2026-12-25 22:00");
    mavie.travel_to(TOKYO);
    // 01:00 in São Paulo.
    mavie.event("2026-12-26 13:00", AlarmFired);

    assert!(!mavie.screen("2026-12-26 13:00").checked_in);
    // The kept one is about the day before.
    assert!(!kept.is_for(&mavie.now("2026-12-26 13:00")));
    mavie.travel_to(SAO_PAULO);
    assert!(mavie.screen("2026-12-26 01:00").checked_in);
}

#[test]
fn a_forgotten_one_stops_the_nudges_of_its_day() {
    let mut mavie = Mavie::new();
    mavie.owner(
        "2026-12-25 09:00",
        pick(mavie_rules::MovementSlot::AfterWork),
    );
    // Until 18:56, between two of them.
    let tracked = train(&mut mavie, 1, "2026-12-25 15:56");

    assert_eq!(mavie.nudges_of("2026-12-25", tracked), []);
}

#[test]
fn a_forgotten_one_keeps_a_lapse_away() {
    let comes_back = |tracks: bool| {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-20 11:00", CheckIn(Movement));
        // The 25th to the 27th are Home Days, and so is the 28th.
        for (id, day) in [(1, 25), (2, 26), (3, 27)] {
            let at = format!("2026-12-{day} 14:00");
            mavie.owner(&at, start_with(id, &routine(id)));
            if tracks && day == 26 {
                track(&mut mavie, &at);
            }
        }
        mavie.situation("2027-01-01 09:00") == Situation::Comeback
    };
    assert!(comes_back(false));
    assert!(!comes_back(true));
}

#[test]
fn an_absence_is_counted_from_the_day_of_a_forgotten_one() {
    let mut mavie = Mavie::new();
    let tracked = train(&mut mavie, 1, "2026-12-25 14:00");

    let sent = mavie.alarms_until("2027-01-20 12:00", tracked.next_wake);

    let mut weekly = sent
        .iter()
        .filter(|(_, push)| push.message == Message::Weekly);
    let (first, _) = weekly.next().unwrap();
    assert!(first.starts_with("2027-01-08"), "{first}");
}

#[test]
fn a_forgotten_one_counts_in_a_vacation_and_does_not_end_it() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", go_until("2026-12-28"));
    train(&mut mavie, 1, "2026-12-25 10:00");
    mavie.event("2026-12-25 13:00", AlarmFired);

    assert_eq!(mavie.situation("2026-12-25 13:00"), Moved);
    assert!(matches!(
        mavie.situation("2026-12-26 13:00"),
        Vacation(back) if back == common::day("2026-12-28")
    ));
}

// More than one a day

#[test]
fn a_second_one_adds_no_flower_and_no_celebration() {
    let first: [&dyn Fn(&mut Mavie); 3] = [
        &|mavie| {
            mavie.owner("2026-12-25 11:00", CheckIn(Movement));
        },
        &|mavie| {
            mavie.owner("2026-12-25 10:00", start(1));
            mavie.owner("2026-12-25 11:00", finish(1, "2026-12-25"));
        },
        &|mavie| {
            train(mavie, 1, "2026-12-25 08:00");
        },
    ];
    for (number, first) in first.into_iter().enumerate() {
        let mut mavie = Mavie::new();
        first(&mut mavie);
        let before = mavie.screen("2026-12-25 12:00");
        assert!(before.can_start_workout(&mavie.now("2026-12-25 12:00")));

        let tapped = mavie.now("2026-12-25 12:00");
        assert!(before.lacks(&start(2), &tapped));
        mavie.owner("2026-12-25 12:00", start(2));
        assert_eq!(mavie.situation("2026-12-25 12:00"), Workout);
        assert!(!mavie.screen("2026-12-25 12:00").lacks(&start(2), &tapped));

        let second = finish(2, "2026-12-25");
        let tapped = mavie.now("2026-12-25 12:05");
        assert!(mavie.screen("2026-12-25 12:05").lacks(&second, &tapped));
        mavie.owner("2026-12-25 12:05", second.clone());

        let screen = mavie.screen("2026-12-25 12:05");
        assert!(!screen.lacks(&second, &tapped));
        assert_eq!(screen.celebration(&second, &tapped, &tapped), None);
        assert_eq!(screen.todays_celebration(), before.todays_celebration());
        assert_eq!(screen.todays_celebration().is_some(), number < 2);
        assert_eq!(screen.flowers(), ONE_FLOWER);
        assert_eq!(mavie.situation("2026-12-25 12:05"), Moved);
    }
}

#[test]
fn moving_without_the_app_on_a_day_that_counts_is_not_celebrated_either() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 10:00", start(1));
    mavie.owner("2026-12-25 11:00", finish(1, "2026-12-25"));
    // On a screen from before.
    mavie.owner("2026-12-25 11:01", CheckIn(Movement));

    let now = mavie.now("2026-12-25 11:01");
    let screen = mavie.screen_at(&now);
    assert_eq!(screen.celebration(&CheckIn(Movement), &now, &now), None);
    assert!(!screen.lacks(&CheckIn(Movement), &now));
    // And there is only one thing to undo.
    undo(&mut mavie, "2026-12-25 11:02");
    assert!(!mavie.screen("2026-12-25 11:02").checked_in);
}

// Undoing

#[test]
fn undoing_takes_back_the_last_thing_that_made_the_day_count() {
    let mut mavie = Mavie::new();
    let undone = |mavie: &Mavie| mavie.screen("2026-12-25 23:00").undo();
    assert_eq!(undone(&mavie), None);
    mavie.owner("2026-12-25 09:00", CheckIn(Movement));
    mavie.owner("2026-12-25 10:00", start(1));
    mavie.owner("2026-12-25 11:00", finish(1, "2026-12-25"));
    // Forgotten at 15:00.
    train(&mut mavie, 2, "2026-12-25 12:00");

    let steps = [
        (UndoWorkout(WorkoutId(2)), true, true),
        (UndoWorkout(WorkoutId(1)), false, true),
        (UndoCheckIn(Movement), false, false),
    ];
    for (action, deletes_sets, leaves_another) in steps {
        let undo = undone(&mavie).unwrap();
        assert_eq!(undo.action, action);
        assert_eq!(undo.deletes_sets, deletes_sets, "{action:?}");
        assert_eq!(undo.leaves_another, leaves_another, "{action:?}");
        let tapped = mavie.now("2026-12-25 22:00");
        assert!(mavie.screen("2026-12-25 22:00").lacks(&action, &tapped));

        // A request that is repeated takes back nothing more.
        for _ in 0..2 {
            mavie.owner("2026-12-25 22:00", action.clone());
            let screen = mavie.screen("2026-12-25 22:00");
            assert!(!screen.lacks(&action, &tapped));
            assert_eq!(screen.celebration(&action, &tapped, &tapped), None);
            assert_eq!(screen.checked_in, leaves_another, "{action:?}");
        }
    }
    assert_eq!(undone(&mavie), None);
    assert_eq!(mavie.screen("2026-12-25 22:00").flowers(), NO_FLOWER);
}

#[test]
fn undoing_gives_the_turn_back() {
    let mut mavie = Mavie::new();
    for id in 1..=3 {
        let change = RoutineChange {
            before: None,
            after: routine(id),
        };
        mavie.owner("2026-12-25 09:00", WriteRoutine(change));
    }
    let next = |mavie: &Mavie| mavie.screen("2026-12-25 12:00").next_routine().unwrap().id;
    train(&mut mavie, 1, "2026-12-25 10:00");
    mavie.owner("2026-12-25 10:30", finish(1, "2026-12-25"));
    train(&mut mavie, 2, "2026-12-25 11:00");
    mavie.owner("2026-12-25 11:30", finish(2, "2026-12-25"));
    assert_eq!(next(&mavie), RoutineId(3));

    assert!(undo(&mut mavie, "2026-12-25 12:00"));
    assert_eq!(next(&mavie), RoutineId(2));
    assert!(undo(&mut mavie, "2026-12-25 12:00"));
    assert_eq!(next(&mavie), RoutineId(1));
    assert_eq!(mavie.situation("2026-12-25 12:00"), Question);
}

#[test]
fn undoing_a_workout_leaves_one_that_runs_and_those_of_other_days() {
    let mut mavie = Mavie::new();
    train(&mut mavie, 1, "2026-12-25 10:00");
    mavie.owner("2026-12-25 10:30", finish(1, "2026-12-25"));
    train(&mut mavie, 2, "2026-12-26 10:00");

    mavie.owner("2026-12-26 10:01", UndoWorkout(WorkoutId(2)));
    assert_eq!(mavie.situation("2026-12-26 10:01"), Workout);
    // Nothing of today counts yet.
    assert_eq!(mavie.screen("2026-12-26 10:01").undo(), None);
    mavie.owner("2026-12-26 10:01", UndoCheckIn(Movement));
    mavie.owner("2026-12-26 10:02", discard(2));
    assert_eq!(mavie.screen("2026-12-26 10:02").flowers(), ONE_FLOWER);
}

#[test]
fn the_nudges_still_to_come_do_after_undoing() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(mavie_rules::MovementSlot::Lunch));
    train(&mut mavie, 1, "2026-12-25 12:30");
    mavie.owner("2026-12-25 12:40", finish(1, "2026-12-25"));
    let undone = mavie.owner("2026-12-25 12:50", UndoWorkout(WorkoutId(1)));

    assert!(!mavie.nudges_of("2026-12-25", undone).is_empty());
}
