//! A Workout that follows a Routine: whose turn it is, and what the owner tracks.

use crate::common;

use common::{Mavie, finish, start, start_with};
use jiff::Zoned;
use mavie_rules::{
    Action::{DiscardWorkout, SaveWorkout, UndoWorkout, WriteRoutine},
    Amount::{self, Minutes, Repetitions, Seconds},
    AmountPart,
    Event::AlarmFired,
    Exercise::{self, LegPress, Plank, PushUp, Treadmill},
    NotAWeight, Outcome, Routine, RoutineChange, RoutineExercise, RoutineId, RunningWorkout,
    Step::{Less, More},
    TrackedSet, Weight, WorkoutId,
};
use serde_json::{Value, json};

// The 25th is a Friday.
const AT: &str = "2026-12-25 11:00";

/// The same, for what the phone does by itself.
fn at() -> Zoned {
    Mavie::new().now(AT)
}

const FOUR_BY_TWELVE: Amount = Repetitions {
    sets: 4,
    repetitions: 12,
};
const TWICE_40_SECONDS: Amount = Seconds {
    sets: 2,
    seconds: 40,
};

/// A Routine of one exercise, called "1" for the id 1.
fn routine(id: u64) -> Routine {
    with(id, &[(LegPress, FOUR_BY_TWELVE)])
}

fn with(id: u64, exercises: &[(Exercise, Amount)]) -> Routine {
    let exercises = exercises.iter().cloned();
    let exercises = exercises.map(|(exercise, amount)| RoutineExercise { exercise, amount });
    Routine {
        id: RoutineId(id),
        name: id.to_string(),
        exercises: exercises.collect(),
        is_tiny: false,
    }
}

/// Mavie with the Routines 1 to `count`.
fn with_routines(count: u64) -> Mavie {
    let mut mavie = Mavie::new();
    for id in 1..=count {
        let after = routine(id);
        mavie.owner(
            AT,
            WriteRoutine(RoutineChange {
                before: None,
                after,
            }),
        );
    }
    mavie
}

/// The name of the next one, if there is any.
fn next(mavie: &Mavie) -> Option<String> {
    let screen = mavie.screen("2026-12-25 23:00");
    screen.next_routine().map(|it| it.name.clone())
}

/// Has the plan stored with only these, in this order.
fn keep(mavie: &mut Mavie, ids: &[u64]) {
    let routines: Vec<_> = ids.iter().map(|id| routine(*id)).collect();
    mavie.store("workout_plan", serde_json::to_value(routines).unwrap());
}

/// The one that runs.
fn running(mavie: &Mavie, at: &str) -> RunningWorkout {
    let now = mavie.now(at);
    mavie.screen_at(&now).workout(&now).unwrap().clone()
}

/// Marks the next set as done just as it is filled in, if there is one.
fn do_set(mavie: &mut Mavie, at: &str) -> Outcome {
    let workout = running(mavie, at);
    let set = workout.current().unwrap().next_set().unwrap();
    let now = mavie.now(at);
    mavie.owner(at, SaveWorkout(workout.with_set(set, &now)))
}

/// A set without weight.
fn count(count: u16) -> TrackedSet {
    let weight = None;
    TrackedSet { count, weight }
}

/// One with as much as the owner typed.
fn with_weight(typed: &str, count: u16) -> TrackedSet {
    let weight = Weight::typed(typed).unwrap();
    TrackedSet { count, weight }
}

/// Starts a Workout and tracks these sets.
fn track(mavie: &mut Mavie, at: &str, id: u64, routine: &Routine, sets: &[TrackedSet]) {
    mavie.owner(at, start_with(id, routine));
    let workout = running(mavie, at);
    let now = mavie.now(at);
    let workout = sets.iter().fold(workout, |it, set| it.with_set(*set, &now));
    mavie.owner(at, SaveWorkout(workout));
}

/// What the exercise that comes next shows of last time, and what is filled in for its next set.
fn shown(mavie: &Mavie, at: &str) -> (Option<TrackedSet>, Option<TrackedSet>) {
    let workout = running(mavie, at);
    let current = workout.current().unwrap();
    (current.last_time, current.next_set())
}

/// What was tracked of each exercise, in the units it is counted in.
fn tracked(workout: &RunningWorkout) -> Vec<Vec<Option<u16>>> {
    let of = |sets: &[Option<TrackedSet>]| sets.iter().map(|it| it.map(|it| it.count)).collect();
    workout.exercises.iter().map(|it| of(&it.sets)).collect()
}

// Whose turn it is

#[test]
fn picking_a_routine_is_enough_for_the_one_after_it_to_be_next() {
    let mut mavie = with_routines(3);
    assert_eq!(next(&mavie).as_deref(), Some("1"));

    let first = mavie.screen(AT).next_routine().unwrap().clone();
    mavie.owner("2026-12-25 12:00", start_with(1, &first));
    let running = mavie.screen("2026-12-25 12:00");
    assert_eq!(running.next_routine().unwrap().name, "2");
    mavie.owner("2026-12-25 12:01", finish(1, "2026-12-25"));
    assert_eq!(next(&mavie).as_deref(), Some("2"));

    // Any can be picked, and after the last comes the first.
    mavie.owner("2026-12-25 13:00", start_with(2, &routine(3)));
    mavie.owner("2026-12-25 13:01", finish(2, "2026-12-25"));
    assert_eq!(next(&mavie).as_deref(), Some("1"));

    // Without a Routine, nothing moves on.
    mavie.owner("2026-12-25 14:00", start(3));
    assert_eq!(next(&mavie).as_deref(), Some("1"));
}

#[test]
fn one_that_leaves_nothing_behind_gives_the_turn_back() {
    let mut mavie = with_routines(3);
    mavie.owner("2026-12-25 12:00", start_with(1, &routine(1)));

    let mut discarded = mavie.clone();
    discarded.owner("2026-12-25 12:01", DiscardWorkout(WorkoutId(1)));
    assert_eq!(next(&discarded).as_deref(), Some("1"));

    let mut forgotten = mavie.clone();
    forgotten.event("2026-12-25 15:00", AlarmFired);
    assert_eq!(next(&forgotten).as_deref(), Some("1"));

    mavie.owner("2026-12-25 12:01", finish(1, "2026-12-25"));
    mavie.owner("2026-12-25 12:02", UndoWorkout(WorkoutId(1)));
    assert_eq!(next(&mavie).as_deref(), Some("1"));
}

#[test]
fn whatever_happens_to_the_plan_the_turn_has_an_answer() {
    assert_eq!(next(&Mavie::new()), None);
    let mut mavie = with_routines(3);
    for id in [1, 2] {
        mavie.owner("2026-12-25 12:00", start_with(id, &routine(id)));
        mavie.owner("2026-12-25 12:01", finish(id, "2026-12-25"));
    }
    // The newest Workout is of the second.
    let kept = |ids: &[u64]| {
        let mut mavie = mavie.clone();
        keep(&mut mavie, ids);
        next(&mavie)
    };
    assert_eq!(kept(&[1, 2, 3]).as_deref(), Some("3"));
    assert_eq!(kept(&[3, 2, 1]).as_deref(), Some("1"));
    assert_eq!(kept(&[1, 2]).as_deref(), Some("1"));
    assert_eq!(kept(&[1, 2, 4]).as_deref(), Some("4"));
    // Once that one is gone, the newest of another tells.
    assert_eq!(kept(&[1, 3]).as_deref(), Some("3"));
    assert_eq!(kept(&[3, 1]).as_deref(), Some("3"));
    assert_eq!(kept(&[4, 3]).as_deref(), Some("4"));
    assert_eq!(kept(&[2]).as_deref(), Some("2"));
    assert_eq!(kept(&[]), None);
}

#[test]
fn all_others_can_be_picked_too() {
    let others = |mavie: &Mavie| -> Vec<String> {
        let screen = mavie.screen(AT);
        screen.other_routines().map(|it| it.name.clone()).collect()
    };
    let mut mavie = with_routines(3);
    assert_eq!(others(&mavie), ["2", "3"]);
    mavie.owner(AT, start_with(1, &routine(1)));
    assert_eq!(others(&mavie), ["1", "3"]);
    assert_eq!(others(&Mavie::new()), [""; 0]);
}

#[test]
fn tiny_ones_take_no_turn_and_the_app_does_not_offer_them_yet() {
    let mut mavie = Mavie::new();
    assert_eq!(next(&mavie), None);
    let tiny = |id| Routine {
        is_tiny: true,
        ..routine(id)
    };
    let plan = [routine(1), tiny(2), routine(3)];
    mavie.store("workout_plan", serde_json::to_value(plan).unwrap());
    mavie.owner("2026-12-25 12:00", start_with(1, &routine(1)));
    mavie.owner("2026-12-25 12:01", finish(1, "2026-12-25"));
    assert_eq!(next(&mavie).as_deref(), Some("3"));
    let screen = mavie.screen(AT);
    let others: Vec<_> = screen.other_routines().map(|it| it.id).collect();
    assert_eq!(others, [RoutineId(1)]);

    // Nor does one move the turn on.
    mavie.owner("2026-12-25 13:00", start_with(2, &tiny(2)));
    mavie.owner("2026-12-25 13:01", finish(2, "2026-12-25"));
    assert_eq!(next(&mavie).as_deref(), Some("3"));
}

// What is tracked

#[test]
fn each_set_is_filled_in_from_the_routine_and_leads_to_the_next() {
    let exercises = [
        (
            LegPress,
            Repetitions {
                sets: 2,
                repetitions: 12,
            },
        ),
        (Plank, TWICE_40_SECONDS),
        (Treadmill, Minutes(10)),
    ];
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &with(1, &exercises)));

    let mut seen = Vec::new();
    while let workout = running(&mavie, AT)
        && let Some((current, set)) = workout.current().and_then(|it| Some((it, it.next_set()?)))
    {
        let (done, all) = (current.count_done(), current.sets.len());
        seen.push((
            current.exercise.clone(),
            current.part(),
            set.count,
            done,
            all,
        ));
        do_set(&mut mavie, AT);
    }
    assert_eq!(
        seen,
        [
            (LegPress, AmountPart::Repetitions, 12, 0, 2),
            (LegPress, AmountPart::Repetitions, 12, 1, 2),
            (Plank, AmountPart::Seconds, 40, 0, 2),
            (Plank, AmountPart::Seconds, 40, 1, 2),
            (Treadmill, AmountPart::Minutes, 10, 0, 1),
        ]
    );
    let some = |count| vec![Some(count); 2];
    let all = tracked(&running(&mavie, AT));
    assert_eq!(all, [some(12), some(40), vec![Some(10)]]);
}

#[test]
fn a_number_changes_only_for_its_set_and_within_limits() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &routine(1)));
    let workout = running(&mavie, AT);
    let current = workout.current().unwrap();
    let set = current.next_set().unwrap();
    let changed = current
        .step(set, More)
        .and_then(|it| current.step(it, More));
    mavie.owner(AT, SaveWorkout(workout.with_set(changed.unwrap(), &at())));

    let workout = running(&mavie, AT);
    assert_eq!(tracked(&workout), [[Some(14), None, None, None]]);
    let current = workout.current().unwrap();
    assert_eq!(current.next_set().unwrap().count, 12);

    // The least and the most, and how far one tap goes.
    let ends = |exercise, amount| {
        let mut mavie = Mavie::new();
        mavie.owner(AT, start_with(1, &with(1, &[(exercise, amount)])));
        let workout = running(&mavie, AT);
        let current = workout.current().unwrap();
        let first = current.next_set().unwrap();
        let end = |step| {
            let mut all = std::iter::successors(Some(first), |it| current.step(*it, step));
            (all.nth(1).unwrap().count, all.last().unwrap().count)
        };
        (end(Less), end(More))
    };
    assert_eq!(ends(LegPress, FOUR_BY_TWELVE), ((11, 1), (13, 50)));
    assert_eq!(ends(Plank, TWICE_40_SECONDS), ((35, 5), (45, 300)));
    assert_eq!(ends(Treadmill, Minutes(10)), ((9, 1), (11, 180)));
}

#[test]
fn a_set_that_was_not_saved_is_made_good_by_the_next() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &routine(1)));
    let lost = running(&mavie, AT).with_set(count(12), &at());
    let next = lost.with_set(count(9), &at());

    mavie.owner(AT, SaveWorkout(next.clone()));
    assert_eq!(
        tracked(&running(&mavie, AT)),
        [[Some(12), Some(9), None, None]]
    );

    // It can arrive twice.
    let once = running(&mavie, "2026-12-25 11:05");
    mavie.owner("2026-12-25 11:05", SaveWorkout(next));
    assert_eq!(running(&mavie, "2026-12-25 11:05"), once);
}

#[test]
fn the_routine_and_the_workout_leave_each_other_alone() {
    let mut mavie = with_routines(2);
    mavie.owner(AT, start_with(1, &routine(1)));
    let before = running(&mavie, AT);
    let plan = mavie.screen(AT).routines;

    let workout = running(&mavie, AT);
    mavie.owner(AT, SaveWorkout(workout.with_set(count(30), &at())));
    assert_eq!(mavie.screen(AT).routines, plan);

    let after = running(&mavie, AT);
    let renamed = Routine {
        name: "Outra".to_owned(),
        ..with(1, &[(Plank, TWICE_40_SECONDS)])
    };
    let changed = serde_json::to_value([renamed]).unwrap();
    for plan in [changed, serde_json::json!([])] {
        mavie.store("workout_plan", plan);
        assert_eq!(running(&mavie, AT), after);
    }
    assert_eq!(after.routine_name(), Some("1"));
    assert_eq!(after.exercises[0].amount, before.exercises[0].amount);
}

#[test]
fn it_starts_as_the_owner_saw_the_routine_even_if_that_is_gone() {
    // Another device deleted it since.
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &routine(1)));
    assert_eq!(tracked(&running(&mavie, AT)), [[None; 4]]);
}

#[test]
fn without_a_routine_there_is_nothing_to_track() {
    let mut mavie = with_routines(1);
    mavie.owner(AT, start(1));
    let workout = running(&mavie, AT);
    assert_eq!(workout.current(), None);
    assert_eq!(workout.exercises, []);
    assert_eq!(workout.routine_name(), None);
}

// Jumping around

/// Three exercises, called "1", with two sets, two sets and one.
fn three() -> Routine {
    let twice = Repetitions {
        sets: 2,
        repetitions: 12,
    };
    let all = [
        (LegPress, twice),
        (Plank, TWICE_40_SECONDS),
        (Treadmill, Minutes(10)),
    ];
    with(1, &all)
}

#[test]
fn it_goes_on_from_the_exercise_that_the_owner_went_to() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &three()));
    assert_eq!(running(&mavie, AT).current_at(), 0);

    let there = running(&mavie, AT).go_to(1).with_set(count(45), &at());
    mavie.owner(AT, SaveWorkout(there));
    // It is kept, so that it holds after the phone closed the app too.
    let workout = running(&mavie, AT);
    assert_eq!(workout.current_at(), 1);
    assert_eq!(
        tracked(&workout),
        [vec![None; 2], vec![Some(45), None], vec![None]]
    );

    // After its last set comes the next in order that is open, and after the last one what was
    // left before.
    let mut seen = Vec::new();
    while let workout = running(&mavie, AT)
        && workout.next_open().is_some()
    {
        do_set(&mut mavie, AT);
        seen.push(running(&mavie, AT).current_at());
    }
    assert_eq!(seen, [2, 0, 0, 0]);
}

#[test]
fn one_that_is_done_leads_on_to_what_is_open() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &three()));
    let minutes = running(&mavie, AT).go_to(2).with_set(count(10), &at());
    // Looking at it once more leads where its last set did.
    let back = minutes.go_to(2);
    assert_eq!(back.current().unwrap().next_set(), None);
    assert_eq!(back.next_open(), Some(0));
    // There is nothing to mark there.
    assert_eq!(back.with_set(count(9), &at()), back);

    let first = back.go_to(0).with_set(count(12), &at());
    assert_eq!(first.next_open(), Some(0));
    assert_eq!(first.with_set(count(12), &at()).current_at(), 1);
    let all = first.with_set(count(12), &at());
    let all = all.with_set(count(40), &at()).with_set(count(40), &at());
    assert_eq!((all.current_at(), all.next_open()), (1, None));

    // There is no further than the last, and nothing to go to without a Routine.
    assert_eq!(all.go_to(3), all);
    mavie.owner(AT, DiscardWorkout(WorkoutId(1)));
    mavie.owner(AT, start(2));
    assert_eq!(running(&mavie, AT).next_open(), None);
}

// Correcting

/// The next set of the current exercise as it is filled in, after `change` to the Workout.
fn next_after(
    mavie: &mut Mavie,
    change: impl FnOnce(RunningWorkout) -> RunningWorkout,
) -> TrackedSet {
    let changed = change(running(mavie, AT));
    mavie.owner(AT, SaveWorkout(changed));
    shown(mavie, AT).1.unwrap()
}

#[test]
fn a_corrected_set_changes_only_itself() {
    let mut mavie = Mavie::new();
    let done = [with_weight("80", 12), with_weight("85", 9)];
    track(&mut mavie, AT, 1, &routine(1), &done);
    let current = running(&mavie, AT).current().unwrap().clone();
    // It begins with what was tracked.
    assert_eq!(current.filled_in(0), Some(done[0]));
    assert_eq!(current.filled_in(2), current.next_set());

    let fixed = with_weight("70", 10);
    let next = next_after(&mut mavie, |it| it.with_set_at(0, Some(fixed), &at()));
    let sets = |mavie: &Mavie| running(mavie, AT).exercises[0].sets.clone();
    assert_eq!(sets(&mavie), [Some(fixed), Some(done[1]), None, None]);
    // The set that was done last tells the weight, and no other.
    assert_eq!(next, with_weight("85", 12));
    // So it does once it is corrected itself.
    let next = next_after(&mut mavie, |it| {
        it.with_set_at(1, Some(with_weight("90", 9)), &at())
    });
    assert_eq!(next, with_weight("90", 12));
}

#[test]
fn a_set_can_be_taken_back_and_is_the_next_then() {
    let mut mavie = Mavie::new();
    let done = [
        with_weight("80", 12),
        with_weight("85", 9),
        with_weight("90", 8),
    ];
    track(&mut mavie, AT, 1, &routine(1), &done);
    let next = next_after(&mut mavie, |it| it.with_set_at(0, None, &at()));
    assert_eq!(next, with_weight("90", 12));
    let current = running(&mavie, AT).current().unwrap().clone();
    assert_eq!((current.next_at(), current.count_done()), (Some(0), 2));

    // Done again, it is the one that was done last, though others stand after it. That is what
    // next time begins with too.
    let again = with_weight("60", 15);
    let next = next_after(&mut mavie, |it| it.with_set(again, &at()));
    assert_eq!(next, with_weight("60", 12));
    let mut next_time = mavie.clone();
    next_time.owner(AT, finish(1, "2026-12-25"));
    next_time.owner("2026-12-26 11:00", start_with(2, &routine(1)));
    assert_eq!(shown(&next_time, "2026-12-26 11:00").0, Some(again));

    // Without it, the last of the others counts, and without any, last time.
    let next = next_after(&mut mavie, |it| it.with_set_at(0, None, &at()));
    assert_eq!(next, with_weight("90", 12));
    let next = next_after(&mut mavie, |it| {
        it.with_set_at(1, None, &at()).with_set_at(2, None, &at())
    });
    assert_eq!(next, count(12));
}

#[test]
fn taking_back_makes_a_done_exercise_the_one_to_go_on_with() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &three()));
    let workout = running(&mavie, AT);
    let done = workout
        .with_set(count(12), &at())
        .with_set(count(12), &at());
    assert_eq!(done.current_at(), 1);
    let back = done.go_to(0).with_set_at(1, None, &at());
    assert_eq!((back.current_at(), back.next_open()), (0, Some(0)));
    // There is no such set.
    assert_eq!(done.with_set_at(2, Some(count(9)), &at()), done);
}

#[test]
fn a_correction_that_arrives_twice_changes_nothing_more() {
    let mut mavie = Mavie::new();
    track(&mut mavie, AT, 1, &routine(1), &[count(12), count(9)]);
    let tapped = mavie.now(AT);
    let workout = running(&mavie, AT);
    let later = mavie.now("2026-12-25 11:01");
    for save in [
        SaveWorkout(workout.with_set_at(0, Some(count(10)), &at())),
        SaveWorkout(workout.with_set_at(0, None, &later)),
    ] {
        assert!(mavie.screen(AT).lacks(&save, &tapped));
        mavie.owner(AT, save.clone());
        assert!(!mavie.screen(AT).lacks(&save, &tapped));
        let once = running(&mavie, "2026-12-25 11:05");
        mavie.owner("2026-12-25 11:05", save);
        assert_eq!(running(&mavie, "2026-12-25 11:05"), once);
    }
}

// Last time

#[test]
fn an_exercise_shows_its_last_set_from_whatever_routine_and_takes_the_weight() {
    let mut mavie = Mavie::new();
    let first = with(1, &[(LegPress, FOUR_BY_TWELVE), (Plank, TWICE_40_SECONDS)]);
    let sets = [with_weight("80", 12), with_weight("82,5", 10)];
    track(&mut mavie, "2026-12-20 11:00", 1, &first, &sets);
    // The first time.
    assert_eq!(
        shown(&mavie, "2026-12-20 11:00"),
        (None, Some(with_weight("82,5", 12)))
    );
    mavie.owner("2026-12-20 12:00", finish(1, "2026-12-20"));

    // One without that exercise, and one in which it was skipped, change nothing.
    track(
        &mut mavie,
        "2026-12-21 11:00",
        2,
        &with(2, &[(Plank, TWICE_40_SECONDS)]),
        &[count(55)],
    );
    assert_eq!(shown(&mavie, "2026-12-21 11:00"), (None, Some(count(40))));
    mavie.owner("2026-12-21 12:00", finish(2, "2026-12-21"));
    track(&mut mavie, "2026-12-22 11:00", 3, &first, &[]);
    mavie.owner("2026-12-22 12:00", finish(3, "2026-12-22"));
    // Nor does one that was discarded.
    track(
        &mut mavie,
        "2026-12-23 11:00",
        4,
        &first,
        &[with_weight("20", 5)],
    );
    mavie.owner("2026-12-23 12:00", DiscardWorkout(WorkoutId(4)));

    let last = Some(with_weight("82,5", 10));
    mavie.owner(AT, start_with(5, &routine(3)));
    // How many is up to the Routine.
    assert_eq!(shown(&mavie, AT), (last, Some(with_weight("82,5", 12))));
    // What is done now is no last time yet.
    mavie.owner(
        AT,
        SaveWorkout(running(&mavie, AT).with_set(count(7), &at())),
    );
    assert_eq!(shown(&mavie, AT).0, last);
}

#[test]
fn a_changed_routine_says_how_many_whatever_was_done_last_time() {
    let first = |exercise, before, done, now| {
        let mut mavie = Mavie::new();
        let before = with(1, &[(exercise, before)]);
        track(&mut mavie, "2026-12-20 11:00", 1, &before, &[done]);
        mavie.owner("2026-12-20 12:00", finish(1, "2026-12-20"));
        let exercise = before.exercises[0].exercise.clone();
        mavie.owner(AT, start_with(2, &with(1, &[(exercise, now)])));
        shown(&mavie, AT)
    };
    let by = |repetitions| Repetitions {
        sets: 3,
        repetitions,
    };
    let twelve = Some(with_weight("40", 12));
    for count in [10, 7] {
        let done = with_weight("40", count);
        assert_eq!(first(LegPress, by(10), done, by(12)), (Some(done), twelve));
    }
    let seconds = |seconds| Seconds { sets: 2, seconds };
    let plank = first(Plank, seconds(30), count(25), seconds(45));
    assert_eq!(plank, (Some(count(25)), Some(count(45))));
    let treadmill = first(Treadmill, Minutes(10), count(8), Minutes(15));
    assert_eq!(treadmill, (Some(count(8)), Some(count(15))));
}

// Weight

#[test]
fn a_changed_weight_holds_for_the_sets_still_to_do() {
    let mut mavie = Mavie::new();
    track(
        &mut mavie,
        "2026-12-20 11:00",
        1,
        &routine(1),
        &[with_weight("80", 12)],
    );
    mavie.owner("2026-12-20 12:00", finish(1, "2026-12-20"));

    let next = |mavie: &Mavie| shown(mavie, AT).1.unwrap();
    let mark = |mavie: &mut Mavie, set| {
        let workout = running(mavie, AT);
        mavie.owner(AT, SaveWorkout(workout.with_set(set, &at())));
    };
    mavie.owner(AT, start_with(2, &routine(1)));
    let filled_in = next(&mavie);
    mark(&mut mavie, filled_in);
    mark(&mut mavie, with_weight("85", 9));
    // The repetitions were for that set alone.
    assert_eq!(next(&mavie), with_weight("85", 12));
    // Also once there is none.
    mark(&mut mavie, count(12));
    assert_eq!(next(&mavie), count(12));

    let sets = running(&mavie, AT).exercises[0].sets.clone();
    let done = [with_weight("80", 12), with_weight("85", 9), count(12)];
    assert_eq!(sets[..3], done.map(Some));
}

#[test]
fn the_first_time_there_is_no_weight_and_it_can_stay_so() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &routine(1)));
    assert_eq!(shown(&mavie, AT), (None, Some(count(12))));
    do_set(&mut mavie, AT);
    mavie.owner("2026-12-25 12:00", finish(1, "2026-12-25"));
    mavie.owner("2026-12-26 11:00", start_with(2, &routine(1)));
    let last = Some(count(12));
    assert_eq!(shown(&mavie, "2026-12-26 11:00"), (last, last));
}

#[test]
fn one_tap_moves_the_weight_by_two_and_a_half() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &routine(1)));
    let workout = running(&mavie, AT);
    let step = |typed, step| {
        let set = with_weight(typed, 12);
        workout.current().unwrap().step_weight(set, step)
    };
    let to = |typed| Some(with_weight(typed, 12));
    assert_eq!(step("80", More), to("82,5"));
    assert_eq!(step("80", Less), to("77,5"));
    assert_eq!(step("7,25", More), to("9,75"));
    assert_eq!(step("", More), to("2,5"));
    assert_eq!(step("2,5", Less), to(""));
    assert_eq!(step("1", Less), to(""));
    assert_eq!(step("", Less), None);
    assert_eq!(step("997", More), to("999,5"));
    assert_eq!(step("998", More), None);
}

#[test]
fn any_weight_can_be_typed_with_a_comma_or_a_point() {
    let kilograms = |typed: &str| Weight::typed(typed).map(|it| it.map(Weight::kilograms));
    for (typed, weight) in [
        ("80", (80, 0)),
        ("7,5", (7, 50)),
        ("7.5", (7, 50)),
        ("1,25", (1, 25)),
        ("12,05", (12, 5)),
        (" 07 ", (7, 0)),
        // Halfway through.
        ("7,", (7, 0)),
        (",5", (0, 50)),
        ("999,99", (999, 99)),
    ] {
        assert_eq!(kilograms(typed), Ok(Some(weight)), "{typed}");
    }
    for typed in ["", " ", "0", "0,", "0,0", ","] {
        assert_eq!(kilograms(typed), Ok(None), "{typed}");
    }
    for typed in ["1000", "1,255", "1,5,", "-5", "+5", "8o", "1.000,5", "7 5"] {
        assert_eq!(kilograms(typed), Err(NotAWeight), "{typed}");
    }
}

#[test]
fn with_body_weight_a_weight_shows_only_once_the_owner_added_one() {
    /// Whether it shows a weight, and whether it can have one.
    fn weight(mavie: &Mavie, at: &str) -> (bool, bool) {
        let workout = running(mavie, at);
        let current = workout.current().unwrap();
        let shows_one = current.shows_weight(current.next_at().unwrap());
        (shows_one, current.can_have_weight())
    }
    let first = |exercise, amount| {
        let mut mavie = Mavie::new();
        mavie.owner(AT, start_with(1, &with(1, &[(exercise, amount)])));
        weight(&mavie, AT)
    };
    assert_eq!(first(LegPress, FOUR_BY_TWELVE), (true, true));
    let own = Exercise::Own("Remada cavalinho".to_owned());
    assert_eq!(first(own, FOUR_BY_TWELVE), (true, true));
    assert_eq!(first(PushUp, FOUR_BY_TWELVE), (false, true));
    assert_eq!(first(Plank, TWICE_40_SECONDS), (false, false));
    assert_eq!(first(Treadmill, Minutes(10)), (false, false));

    let mut mavie = Mavie::new();
    let push_ups = with(1, &[(PushUp, FOUR_BY_TWELVE)]);
    track(
        &mut mavie,
        "2026-12-20 11:00",
        1,
        &push_ups,
        &[with_weight("5", 12)],
    );
    assert_eq!(weight(&mavie, "2026-12-20 11:00"), (true, true));
    mavie.owner("2026-12-20 12:00", finish(1, "2026-12-20"));
    mavie.owner(AT, start_with(2, &push_ups));
    assert_eq!(weight(&mavie, AT), (true, true));
    assert_eq!(shown(&mavie, AT).1, Some(with_weight("5", 12)));

    // One that was done with it shows it, whatever holds by now.
    let workout = running(&mavie, AT).with_set(with_weight("5", 12), &at());
    let workout = workout.with_set(count(12), &at());
    let current = workout.current().unwrap();
    let shows = [0, 1, 2].map(|set| current.shows_weight(set));
    assert_eq!(shows, [true, false, false]);
}

#[test]
fn a_workout_stored_before_there_was_weight_still_loads() {
    let mut mavie = Mavie::new();
    let exercise = json!({
        "exercise": "leg_press",
        "amount": { "repetitions": { "sets": 2, "repetitions": 12 } },
        "sets": [{ "count": 11 }, null],
    });
    let workout = |id: u64, day: &str, finished: Value| {
        json!({
            "id": id,
            "day": day,
            "started": format!("{day}T13:00:00Z"),
            "day_ends": "2026-12-26T07:00:00Z",
            "finished": finished,
            "routine": { "id": 1, "name": "1" },
            "exercises": [exercise],
        })
    };
    let finished = workout(1, "2026-12-24", json!("2026-12-24T14:00:00Z"));
    mavie.store(
        "workouts",
        json!([finished, workout(2, "2026-12-25", Value::Null)]),
    );
    assert_eq!(tracked(&running(&mavie, AT)), [[Some(11), None]]);
    // That one began without a last time.
    assert_eq!(shown(&mavie, AT), (None, Some(count(12))));
    mavie.owner(AT, finish(2, "2026-12-25"));
    mavie.owner("2026-12-25 12:00", start_with(3, &routine(1)));
    assert_eq!(shown(&mavie, "2026-12-25 12:00").0, Some(count(11)));
}

// Forgotten

#[test]
fn a_forgotten_one_ends_three_hours_after_the_last_set() {
    let runs = |mavie: &Mavie, at: &str| {
        let now = mavie.now(at);
        mavie.screen_at(&now).workout(&now).is_some()
    };
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 14:00", start_with(1, &routine(1)));
    let saved = do_set(&mut mavie, "2026-12-25 15:30");
    let workout = running(&mavie, "2026-12-25 15:30");
    assert!(runs(&mavie, "2026-12-25 18:29"));
    assert!(!runs(&mavie, "2026-12-25 18:30"));
    // Water calls before that.
    assert_eq!(mavie.local(saved.next_wake), "2026-12-25 17:00");
    let mut late = mavie.clone();
    let woken = late.event("2026-12-25 17:00", AlarmFired);
    assert_eq!(late.local(woken.next_wake), "2026-12-25 18:30");

    // The same again is nothing new.
    mavie.owner("2026-12-25 16:00", SaveWorkout(workout.clone()));
    assert!(!runs(&mavie, "2026-12-25 18:30"));

    // What comes once it is gone brings nothing back.
    mavie.owner("2026-12-25 18:30", SaveWorkout(workout.clone()));
    assert!(!runs(&mavie, "2026-12-25 18:30"));

    // Its day ends it all the same.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-26 01:30", start_with(1, &routine(1)));
    do_set(&mut mavie, "2026-12-26 02:30");
    assert!(runs(&mavie, "2026-12-26 03:59"));
    assert!(!runs(&mavie, "2026-12-26 04:00"));
}

// Saved or not

#[test]
fn a_fresh_screen_tells_whether_a_set_was_saved() {
    let mut mavie = Mavie::new();
    mavie.owner(AT, start_with(1, &routine(1)));
    let tapped = mavie.now(AT);
    let save = SaveWorkout(running(&mavie, AT).with_set(count(12), &at()));
    let lacks = |mavie: &Mavie| mavie.screen(AT).lacks(&save, &tapped);
    assert!(lacks(&mavie));

    let mut other = mavie.clone();
    mavie.owner(AT, save.clone());
    assert!(!lacks(&mavie));

    // A day that is over by now changes nothing about that.
    assert!(!mavie.screen("2026-12-25 12:00").lacks(&save, &tapped));

    // It was discarded on another device, so the set is kept nowhere.
    other.owner(AT, DiscardWorkout(WorkoutId(1)));
    other.owner(AT, save.clone());
    assert!(lacks(&other));
    // Another one stays as it is.
    other.owner(AT, start_with(2, &routine(1)));
    other.owner(AT, save.clone());
    assert_eq!(tracked(&running(&other, AT)), [[None; 4]]);
    assert!(lacks(&other));
}
