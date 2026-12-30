//! The owner's Workout Plan, whose Routines are made by picking exercises.

use crate::common;

use common::Mavie;
use mavie_rules::{
    Action::WriteRoutine,
    Amount::{Minutes, Repetitions, Seconds},
    Exercise, ExerciseGroup, MovementPlace, Routine, RoutineDraft, RoutineId, Screen,
};

const FIRST: RoutineId = RoutineId(1);
const AT: &str = "2026-12-25 11:00";

/// What the app calls a new one.
fn name(letters: &str) -> String {
    format!("Ficha {letters}")
}

/// Picks these for a new Routine, as the app does.
fn pick(screen: &Screen, id: RoutineId, exercises: &[Exercise]) -> RoutineDraft {
    let mut draft = screen.new_routine(id, name);
    for exercise in exercises {
        draft.toggle(exercise);
    }
    draft
}

/// Picks these for a new Routine, and saves it.
fn make(mavie: &mut Mavie, id: RoutineId, exercises: &[Exercise]) -> Routine {
    let routine = pick(&mavie.screen(AT), id, exercises).wanted();
    mavie.owner(AT, WriteRoutine(routine.clone()));
    routine
}

#[test]
fn each_exercise_arrives_counted_as_what_it_is() {
    let mut mavie = Mavie::new();
    make(
        &mut mavie,
        FIRST,
        &[Exercise::LegPress, Exercise::Plank, Exercise::Treadmill],
    );

    let screen = mavie.screen("2027-03-01 11:00");
    let [routine] = &screen.routines[..] else {
        panic!("{:?}", screen.routines);
    };
    assert_eq!(routine.name, "Ficha A");
    let exercises = routine.exercises.iter();
    let exercises: Vec<_> = exercises
        .map(|it| (it.exercise.clone(), it.amount))
        .collect();
    let (sets, repetitions, seconds) = (3, 10, 30);
    assert_eq!(
        exercises,
        [
            (Exercise::LegPress, Repetitions { sets, repetitions }),
            (Exercise::Plank, Seconds { sets, seconds }),
            (Exercise::Treadmill, Minutes(10)),
        ]
    );
}

#[test]
fn new_ones_are_named_by_the_first_letter_that_is_free() {
    let mut mavie = Mavie::new();
    let names = |mavie: &Mavie| -> Vec<String> {
        let routines = mavie.screen(AT).routines.into_iter();
        routines.map(|it| it.name).collect()
    };
    for id in 1..=28 {
        make(&mut mavie, RoutineId(id), &[Exercise::Lunge]);
    }
    let made = names(&mavie);
    assert_eq!(made[..3], ["Ficha A", "Ficha B", "Ficha C"]);
    assert_eq!(made[25..], ["Ficha Z", "Ficha AA", "Ficha AB"]);

    // One that the owner has under another name leaves its letter free, and takes that of its own.
    let mut mavie = Mavie::new();
    let mut routine = make(&mut mavie, FIRST, &[Exercise::Lunge]);
    routine.name = "ficha b".to_owned();
    mavie.owner(AT, WriteRoutine(routine));
    make(&mut mavie, RoutineId(2), &[Exercise::Lunge]);
    make(&mut mavie, RoutineId(3), &[Exercise::Lunge]);
    assert_eq!(names(&mavie), ["ficha b", "Ficha A", "Ficha C"]);
}

#[test]
fn one_sent_twice_is_one_and_the_screen_tells_whether_it_was_saved() {
    let mut mavie = Mavie::new();
    let routine = pick(&mavie.screen(AT), FIRST, &[Exercise::PushUp]).wanted();
    let write = WriteRoutine(routine.clone());
    let tapped = mavie.now(AT);
    assert!(mavie.screen(AT).lacks(&write, &tapped));

    mavie.owner(AT, write.clone());
    mavie.owner(AT, write.clone());

    // It belongs to no day.
    let screen = mavie.screen("2026-12-27 11:00");
    assert_eq!(screen.routines, [routine]);
    assert!(!screen.lacks(&write, &tapped));
}

#[test]
fn one_without_exercises_is_never_kept_and_empties_no_other() {
    let mut mavie = Mavie::new();
    let draft = mavie.screen(AT).new_routine(FIRST, name);
    assert_eq!(draft.count(), 0);
    mavie.owner(AT, WriteRoutine(draft.wanted()));
    assert_eq!(mavie.screen(AT).routines, []);

    let kept = make(&mut mavie, FIRST, &[Exercise::PushUp]);
    let mut empty = kept.clone();
    empty.exercises.clear();
    mavie.owner(AT, WriteRoutine(empty.clone()));

    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, [kept]);
    assert!(screen.lacks(&WriteRoutine(empty), &mavie.now(AT)));
}

#[test]
fn more_can_be_picked_for_one_and_what_was_there_keeps_its_place_and_numbers() {
    let mut mavie = Mavie::new();
    let mut routine = make(&mut mavie, FIRST, &[Exercise::PushUp, Exercise::Plank]);
    let other = make(&mut mavie, RoutineId(2), &[Exercise::Walk]);
    let (sets, repetitions) = (4, 12);
    routine.exercises[0].amount = Repetitions { sets, repetitions };
    mavie.owner(AT, WriteRoutine(routine.clone()));

    let mut draft = RoutineDraft::extend(&routine);
    assert!(draft.has(&Exercise::PushUp));
    assert!(!draft.has(&Exercise::Superman));
    draft.toggle(&Exercise::Superman);
    // A tap by mistake, taken back.
    draft.toggle(&Exercise::PushUp);
    draft.toggle(&Exercise::PushUp);
    draft.toggle(&Exercise::Plank);
    assert_eq!(draft.count(), 2);
    mavie.owner(AT, WriteRoutine(draft.wanted()));

    let screen = mavie.screen(AT);
    let after = &screen.routines[0];
    assert_eq!(after.name, "Ficha A");
    assert_eq!(after.exercises[0], routine.exercises[0]);
    assert_eq!(after.exercises[1].exercise, Exercise::Superman);
    assert_eq!(after.exercises.len(), 2);
    assert_eq!(screen.routines[1], other);
}

#[test]
fn what_is_picked_is_only_given_up_once_it_is_saved_or_changes_nothing() {
    let mut mavie = Mavie::new();
    let before = mavie.screen(AT);
    let mut draft = before.new_routine(FIRST, name);
    assert!(!draft.is_changed());
    draft.toggle(&Exercise::PushUp);
    assert!(draft.is_changed());
    draft.toggle(&Exercise::PushUp);
    assert!(!draft.is_changed());

    draft.toggle(&Exercise::PushUp);
    assert!(!before.has_routine(&draft.wanted()));
    mavie.owner(AT, WriteRoutine(draft.wanted()));
    let after = mavie.screen(AT);
    assert!(after.has_routine(&draft.wanted()));

    let mut draft = RoutineDraft::extend(&after.routines[0]);
    assert!(!draft.is_changed());
    draft.toggle(&Exercise::Plank);
    assert!(draft.is_changed());
    assert!(!after.has_routine(&draft.wanted()));
}

#[test]
fn one_of_the_owners_own_is_counted_in_repetitions_takes_a_weight_and_fits_every_place() {
    let own = Exercise::Own("Remada cavalinho".to_owned());
    let mut mavie = Mavie::new();
    make(&mut mavie, FIRST, &[own.clone(), Exercise::Plank]);

    let screen = mavie.screen("2027-03-01 11:00");
    let kept = &screen.routines[0].exercises[0];
    let (sets, repetitions) = (3, 10);
    assert_eq!(kept.exercise, own);
    assert_eq!(kept.amount, Repetitions { sets, repetitions });
    assert_eq!(own.group(), ExerciseGroup::Own);
    assert!(!own.is_bodyweight());
    for place in MovementPlace::ALL {
        assert!(own.is_possible_at(place));
    }
}

#[test]
fn the_list_has_what_is_common_for_each_muscle_and_cardio() {
    let of = |group| {
        let all = Exercise::ALL.iter();
        all.filter(move |it| it.group() == group).count()
    };
    let counts: Vec<_> = ExerciseGroup::ALL.iter().map(|it| of(*it)).collect();
    // Those of the owner's own, legs, glutes, chest, back, shoulders, arms, abs, cardio.
    assert_eq!(counts, [0, 12, 6, 7, 8, 6, 8, 6, 6]);
}

#[test]
fn the_list_knows_what_is_done_with_body_weight_and_where() {
    let all = |is: &dyn Fn(&Exercise) -> bool| -> Vec<Exercise> {
        let all = Exercise::ALL.iter();
        all.filter(|it| is(it)).cloned().collect()
    };
    use Exercise::*;
    assert_eq!(
        all(&Exercise::is_bodyweight),
        [
            BodyweightSquat,
            Lunge,
            StepUp,
            StandingCalfRaise,
            HipThrust,
            GluteKickback,
            PushUp,
            KneePushUp,
            Superman,
            BenchDip,
            Plank,
            SidePlank,
            Crunch,
            BicycleCrunch,
            LegRaise,
        ]
    );
    let at = |place| all(&|it: &Exercise| it.is_possible_at(place));
    assert_eq!(at(MovementPlace::Treadmill), [Treadmill]);
    assert_eq!(at(MovementPlace::Outside), [Bicycle, Walk]);
    let at_home = at(MovementPlace::Home);
    let with_dumbbells = [
        DumbbellRow,
        DumbbellShoulderPress,
        LateralRaise,
        FrontRaise,
        AlternatingCurl,
        HammerCurl,
        OverheadTricepsExtension,
        Walk,
    ];
    let expected = |it: &Exercise| it.is_bodyweight() || with_dumbbells.contains(it);
    assert_eq!(at_home, all(&expected));
    let not_at_gym = all(&|it: &Exercise| !it.is_possible_at(MovementPlace::Gym));
    assert_eq!(not_at_gym, [Treadmill, Walk]);
}
