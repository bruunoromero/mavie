//! The owner's Workout Plan, whose Routines are made by picking exercises.

use crate::common;

use common::Mavie;
use mavie_rules::{
    Action::{self, DeleteRoutine, WriteRoutine},
    Amount::{self, Minutes, Repetitions, Seconds},
    AmountPart, Event, Exercise, ExerciseGroup, MovementPlace, Routine, RoutineChange,
    RoutineDraft, RoutineId, Screen, Step,
};
use std::slice;

const FIRST: RoutineId = RoutineId(1);
const AT: &str = "2026-12-25 11:00";

/// Mavie after the owner deleted the one that is there from the start.
fn without_routines() -> Mavie {
    let mut mavie = Mavie::new();
    for first in mavie.screen(AT).routines {
        mavie.owner(AT, DeleteRoutine(first));
    }
    mavie
}

/// The same Routine, for hard days or no longer.
fn tiny(routine: &Routine, is_tiny: bool) -> Routine {
    Routine {
        is_tiny,
        ..routine.clone()
    }
}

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
    let draft = pick(&mavie.screen(AT), id, exercises);
    mavie.owner(AT, WriteRoutine(draft.change()));
    draft.wanted()
}

/// Gives a Routine that was like `before` all that `after` has.
fn change(before: &Routine, after: &Routine) -> Action {
    WriteRoutine(RoutineChange {
        before: Some(before.clone()),
        after: after.clone(),
    })
}

/// How many of each part.
fn numbers(amount: Amount) -> Vec<(AmountPart, u16)> {
    amount.parts()
}

#[test]
fn numbers_change_one_step_at_a_time_within_their_limits() {
    let changed = |exercise: &Exercise, part, step, times| {
        let step = |amount: Amount, _| amount.step(part, step).unwrap_or(amount);
        numbers((0..times).fold(exercise.amount(), step))
    };
    use AmountPart::*;
    let press = &Exercise::LegPress;
    assert_eq!(
        changed(press, Sets, Step::More, 1),
        [(Sets, 4), (Repetitions, 10)]
    );
    assert_eq!(
        changed(press, Repetitions, Step::Less, 2),
        [(Sets, 3), (Repetitions, 8)]
    );
    let plank = &Exercise::Plank;
    assert_eq!(
        changed(plank, Seconds, Step::More, 3),
        [(Sets, 3), (Seconds, 45)]
    );
    assert_eq!(
        changed(&Exercise::Treadmill, Minutes, Step::More, 5),
        [(Minutes, 15)]
    );

    // As far as each goes.
    let ends = |exercise: &Exercise, part| {
        let end = |step| {
            let all = changed(exercise, part, step, 1_000);
            all.into_iter().find(|it| it.0 == part).unwrap().1
        };
        (end(Step::Less), end(Step::More))
    };
    assert_eq!(ends(press, Sets), (1, 10));
    assert_eq!(ends(press, Repetitions), (1, 50));
    assert_eq!(ends(plank, Sets), (1, 10));
    assert_eq!(ends(plank, Seconds), (5, 300));
    assert_eq!(ends(&Exercise::Treadmill, Minutes), (1, 180));
    // Nothing changes in what an exercise isn't counted in.
    assert_eq!(press.amount().step(Minutes, Step::More), None);
}

#[test]
fn the_owner_changes_numbers_order_exercises_and_name_of_one() {
    let mut mavie = without_routines();
    let made = make(
        &mut mavie,
        FIRST,
        &[Exercise::PushUp, Exercise::Plank, Exercise::Walk],
    );
    let other = make(&mut mavie, RoutineId(2), &[Exercise::Walk]);
    let four_sets = Exercise::PushUp.amount().step(AmountPart::Sets, Step::More);
    let changes: [&dyn Fn(&Routine) -> Routine; 5] = [
        &|it| it.with_amount(&Exercise::PushUp, four_sets.unwrap()),
        &|it| it.with_moved(&Exercise::PushUp, 2),
        &|it| it.with_moved(&Exercise::Walk, 0),
        &|it| it.without(&Exercise::Plank).unwrap(),
        &|it| it.renamed("  Dia de casa ").unwrap(),
    ];
    let mut now = made;
    for one in changes {
        let after = one(&now);
        assert_ne!(after, now);
        let action = change(&now, &after);
        assert!(mavie.screen(AT).lacks(&action, &mavie.now(AT)));
        mavie.owner(AT, action.clone());
        // It may come again.
        mavie.owner(AT, action.clone());
        assert!(!mavie.screen(AT).lacks(&action, &mavie.now(AT)));
        now = after;
    }
    let screen = mavie.screen(AT);
    assert_eq!(screen.routines[1], other);
    let routine = &screen.routines[0];
    assert_eq!(routine.name, "Dia de casa");
    let exercises = routine
        .exercises
        .iter()
        .map(|it| (it.exercise.clone(), it.amount));
    assert_eq!(
        exercises.collect::<Vec<_>>(),
        [
            (Exercise::Walk, Minutes(10)),
            (Exercise::PushUp, four_sets.unwrap()),
        ]
    );
}

#[test]
fn one_always_has_a_name() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp]);
    assert_eq!(made.renamed(" \n "), None);
    let blank = Routine {
        name: " ".to_owned(),
        ..made.clone()
    };
    mavie.owner(AT, change(&made, &blank));
    assert_eq!(mavie.screen(AT).routines, [made]);
}

#[test]
fn the_last_exercise_can_not_be_taken_out() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp, Exercise::Plank]);
    let last = made.without(&Exercise::PushUp).unwrap();
    assert_eq!(last.exercises.len(), 1);
    assert_eq!(last.without(&Exercise::Plank), None);
}

#[test]
fn a_change_from_another_device_is_kept_and_the_screen_says_so() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp, Exercise::Plank]);
    let elsewhere = made.without(&Exercise::Plank).unwrap();
    mavie.owner(AT, change(&made, &elsewhere));

    // Here it still looks as before.
    let here = change(&made, &made.renamed("Dia de casa").unwrap());
    mavie.owner(AT, here.clone());
    let delete = DeleteRoutine(made.clone());
    mavie.owner(AT, delete.clone());

    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, slice::from_ref(&elsewhere));
    for action in [&here, &delete] {
        assert!(screen.lacks(action, &mavie.now(AT)));
        assert!(screen.is_overtaken(action));
    }
    // One that only got lost isn't.
    let lost = change(&elsewhere, &elsewhere.renamed("Dia de casa").unwrap());
    assert!(!screen.is_overtaken(&lost));
    assert!(!screen.is_overtaken(&DeleteRoutine(elsewhere.clone())));

    // Nor does a change bring back one that was deleted.
    mavie.owner(AT, DeleteRoutine(elsewhere));
    mavie.owner(AT, lost.clone());
    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, []);
    assert!(screen.is_overtaken(&lost));
}

#[test]
fn a_tiny_one_is_there_from_the_start_and_never_comes_back_once_deleted() {
    let mut mavie = Mavie::new();
    let [first] = &mavie.screen(AT).routines[..] else {
        panic!("{:?}", mavie.screen(AT).routines);
    };
    let first = first.clone();
    assert!(first.is_tiny);
    assert_eq!(first.name, "10 min de esteira");
    let [treadmill] = &first.exercises[..] else {
        panic!("{:?}", first.exercises);
    };
    assert_eq!(treadmill.exercise, Exercise::Treadmill);
    assert_eq!(treadmill.amount, Minutes(10));

    // It changes like any other.
    let changed = first.renamed("Episódio na esteira").unwrap();
    mavie.owner(AT, change(&first, &changed));
    assert_eq!(mavie.screen(AT).routines, slice::from_ref(&changed));

    mavie.owner(AT, DeleteRoutine(changed));
    mavie.event("2026-12-26 11:00", Event::AppOpened);
    assert_eq!(mavie.screen("2027-03-01 11:00").routines, []);
}

#[test]
fn any_number_can_be_tiny_and_no_longer_be() {
    let mut mavie = Mavie::new();
    let ids = [FIRST, RoutineId(2)];
    let made = ids.map(|id| make(&mut mavie, id, &[Exercise::PushUp]));
    let are_tiny = |mavie: &Mavie| -> Vec<bool> {
        let routines = mavie.screen("2027-03-01 11:00").routines.into_iter();
        routines.map(|it| it.is_tiny).collect()
    };
    assert_eq!(are_tiny(&mavie), [true, false, false]);
    for one in &made {
        let mark = change(one, &tiny(one, true));
        assert!(mavie.screen(AT).lacks(&mark, &mavie.now(AT)));
        mavie.owner(AT, mark.clone());
        // It may come again.
        mavie.owner(AT, mark.clone());
        assert!(!mavie.screen(AT).lacks(&mark, &mavie.now(AT)));
    }
    assert_eq!(are_tiny(&mavie), [true, true, true]);
    mavie.owner(AT, change(&tiny(&made[0], true), &made[0]));
    assert_eq!(are_tiny(&mavie), [true, false, true]);
}

#[test]
fn picking_for_a_tiny_one_leaves_it_tiny_also_if_it_was_deleted_meanwhile() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp]);
    let marked = tiny(&made, true);
    mavie.owner(AT, change(&made, &marked));
    let mut draft = RoutineDraft::extend(&marked);
    draft.toggle(&Exercise::Plank);
    assert!(draft.wanted().is_tiny);

    mavie.owner(AT, DeleteRoutine(marked));
    let anew = mavie.screen(AT).go_on_with(draft).unwrap();
    mavie.owner(AT, WriteRoutine(anew.change()));
    assert!(mavie.screen(AT).routines[0].is_tiny);
}

#[test]
fn one_is_deleted_and_stays_so() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp]);
    let other = make(&mut mavie, RoutineId(2), &[Exercise::Walk]);
    let delete = DeleteRoutine(made);
    assert!(mavie.screen(AT).lacks(&delete, &mavie.now(AT)));
    mavie.owner(AT, delete.clone());
    mavie.owner(AT, delete.clone());
    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, [other]);
    assert!(!screen.lacks(&delete, &mavie.now(AT)));
    assert!(!screen.is_overtaken(&delete));
}

#[test]
fn what_is_picked_joins_what_another_device_changed() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp, Exercise::Plank]);
    let mut draft = RoutineDraft::extend(&made);
    let unchanged = draft.clone();
    draft.toggle(&Exercise::Plank);
    draft.toggle(&Exercise::Superman);
    draft.toggle(&Exercise::Walk);
    // Nothing happened yet.
    assert_eq!(
        mavie.screen(AT).go_on_with(draft.clone()),
        Some(draft.clone())
    );

    let mut elsewhere = pick_more(&made, &[Exercise::Walk, Exercise::Crunch]);
    elsewhere = elsewhere.renamed("Dia de casa").unwrap();
    mavie.owner(AT, change(&made, &elsewhere));
    mavie.owner(AT, WriteRoutine(draft.change()));
    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, [elsewhere.clone()]);

    let joined = screen.go_on_with(draft).unwrap();
    let names = |routine: &Routine| -> Vec<_> {
        routine
            .exercises
            .iter()
            .map(|it| it.exercise.clone())
            .collect()
    };
    assert_eq!(
        names(&joined.wanted()),
        [
            Exercise::PushUp,
            Exercise::Walk,
            Exercise::Crunch,
            Exercise::Superman
        ]
    );
    assert_eq!(joined.wanted().name, "Dia de casa");
    mavie.owner(AT, WriteRoutine(joined.change()));
    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, [joined.wanted()]);
    // It is saved, so there is nothing left to go on with.
    assert_eq!(screen.go_on_with(joined.clone()), None);
    // Without a pick, it is about what is there now.
    let fresh = screen.go_on_with(unchanged.clone()).unwrap();
    assert_eq!(fresh, RoutineDraft::extend(&screen.routines[0]));

    // Once the Routine is gone, what was picked makes one anew.
    let mut draft = RoutineDraft::extend(&joined.wanted());
    draft.toggle(&Exercise::Plank);
    mavie.owner(AT, DeleteRoutine(joined.wanted()));
    let screen = mavie.screen(AT);
    assert_eq!(screen.go_on_with(unchanged), None);
    let anew = screen.go_on_with(draft.clone()).unwrap();
    mavie.owner(AT, WriteRoutine(anew.change()));
    assert_eq!(names(&mavie.screen(AT).routines[0]), names(&draft.wanted()));
}

fn pick_more(routine: &Routine, exercises: &[Exercise]) -> Routine {
    let mut draft = RoutineDraft::extend(routine);
    for exercise in exercises {
        draft.toggle(exercise);
    }
    draft.wanted()
}

#[test]
fn each_exercise_arrives_counted_as_what_it_is() {
    let mut mavie = without_routines();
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
    let mut mavie = without_routines();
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
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::Lunge]);
    mavie.owner(AT, change(&made, &made.renamed("ficha b").unwrap()));
    make(&mut mavie, RoutineId(2), &[Exercise::Lunge]);
    make(&mut mavie, RoutineId(3), &[Exercise::Lunge]);
    assert_eq!(names(&mavie), ["ficha b", "Ficha A", "Ficha C"]);
}

#[test]
fn one_sent_twice_is_one_and_the_screen_tells_whether_it_was_saved() {
    let mut mavie = without_routines();
    let draft = pick(&mavie.screen(AT), FIRST, &[Exercise::PushUp]);
    let write = WriteRoutine(draft.change());
    let tapped = mavie.now(AT);
    assert!(mavie.screen(AT).lacks(&write, &tapped));

    mavie.owner(AT, write.clone());
    mavie.owner(AT, write.clone());

    // It belongs to no day.
    let screen = mavie.screen("2026-12-27 11:00");
    assert_eq!(screen.routines, [draft.wanted()]);
    assert!(!screen.lacks(&write, &tapped));
}

#[test]
fn one_without_exercises_is_never_kept_and_empties_no_other() {
    let mut mavie = without_routines();
    let draft = mavie.screen(AT).new_routine(FIRST, name);
    assert_eq!(draft.count(), 0);
    mavie.owner(AT, WriteRoutine(draft.change()));
    assert_eq!(mavie.screen(AT).routines, []);

    let kept = make(&mut mavie, FIRST, &[Exercise::PushUp]);
    let mut empty = kept.clone();
    empty.exercises.clear();
    let write = change(&kept, &empty);
    mavie.owner(AT, write.clone());

    let screen = mavie.screen(AT);
    assert_eq!(screen.routines, [kept]);
    assert!(screen.lacks(&write, &mavie.now(AT)));
}

#[test]
fn more_can_be_picked_for_one_and_what_was_there_keeps_its_place_and_numbers() {
    let mut mavie = without_routines();
    let made = make(&mut mavie, FIRST, &[Exercise::PushUp, Exercise::Plank]);
    let other = make(&mut mavie, RoutineId(2), &[Exercise::Walk]);
    let (sets, repetitions) = (4, 12);
    let routine = made.with_amount(&Exercise::PushUp, Repetitions { sets, repetitions });
    mavie.owner(AT, change(&made, &routine));

    let mut draft = RoutineDraft::extend(&routine);
    assert!(draft.has(&Exercise::PushUp));
    assert!(!draft.has(&Exercise::Superman));
    draft.toggle(&Exercise::Superman);
    // A tap by mistake, taken back.
    draft.toggle(&Exercise::PushUp);
    draft.toggle(&Exercise::PushUp);
    draft.toggle(&Exercise::Plank);
    assert_eq!(draft.count(), 2);
    mavie.owner(AT, WriteRoutine(draft.change()));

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
    let mut mavie = without_routines();
    let before = mavie.screen(AT);
    let mut draft = before.new_routine(FIRST, name);
    assert!(!draft.is_changed());
    draft.toggle(&Exercise::PushUp);
    assert!(draft.is_changed());
    draft.toggle(&Exercise::PushUp);
    assert!(!draft.is_changed());

    draft.toggle(&Exercise::PushUp);
    mavie.owner(AT, WriteRoutine(draft.change()));
    let after = mavie.screen(AT);

    let mut draft = RoutineDraft::extend(&after.routines[0]);
    assert!(!draft.is_changed());
    draft.toggle(&Exercise::Plank);
    assert!(draft.is_changed());
}

#[test]
fn one_of_the_owners_own_is_counted_in_repetitions_takes_a_weight_and_fits_every_place() {
    let own = Exercise::Own("Remada cavalinho".to_owned());
    let mut mavie = without_routines();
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
