//! Sets that the phone keeps until they are saved, which can be long after, and those of two
//! devices.

use crate::common;

use common::{Mavie, discard, finish, is_about_another_habit, start_with};
use mavie_rules::{
    Action::{self, AnswerPlanProposal, CheckIn, Later, SaveWorkout, UndoWorkout},
    Amount::Repetitions,
    Event::AlarmFired,
    Exercise::{LegPress, Plank},
    Habit::Movement,
    Routine, RoutineExercise, RoutineId, RunningWorkout, Screen,
    Situation::{self, Moved, Question, Workout},
    TrackedSet, WorkoutId,
};

// The 25th is a Friday, a Home Day.
const START: &str = "2026-12-25 14:00";

fn routine(id: u64) -> Routine {
    let amount = Repetitions {
        sets: 3,
        repetitions: 10,
    };
    let exercises = [LegPress, Plank].map(|exercise| RoutineExercise { exercise, amount });
    Routine {
        id: RoutineId(id),
        name: id.to_string(),
        exercises: exercises.into(),
        is_tiny: false,
    }
}

/// Mavie with a Workout that began at 14:00, and that as a phone has it.
fn training() -> (Mavie, RunningWorkout) {
    let mut mavie = Mavie::new();
    // Only the backend makes a Proposal, so none is to come.
    mavie.owner(START, AnswerPlanProposal);
    mavie.owner(START, start_with(1, &routine(1)));
    let phone = running(&mavie.screen(START), &mavie, START).unwrap();
    (mavie, phone)
}

fn running(screen: &Screen, mavie: &Mavie, at: &str) -> Option<RunningWorkout> {
    screen.workout(&mavie.now(at)).cloned()
}

fn set(count: u16) -> TrackedSet {
    let weight = None;
    TrackedSet { count, weight }
}

/// The next set of the exercise that `phone` is at.
fn does(phone: &mut RunningWorkout, mavie: &Mavie, at: &str, count: u16) {
    *phone = phone.with_set(set(count), &mavie.now(at));
}

fn corrects(phone: &mut RunningWorkout, mavie: &Mavie, at: &str, place: usize, to: Option<u16>) {
    *phone = phone.with_set_at(place, to.map(set), &mavie.now(at));
}

/// What was tracked of the first exercise.
fn sets(workout: &RunningWorkout) -> Vec<Option<u16>> {
    let sets = workout.exercises[0].sets.iter();
    sets.map(|it| it.map(|it| it.count)).collect()
}

/// The same in what runs.
fn saved(mavie: &Mavie, at: &str) -> Vec<Option<u16>> {
    sets(&running(&mavie.screen(at), mavie, at).unwrap())
}

/// A new screen on a phone that has this Workout.
fn seen(mavie: &Mavie, at: &str, phone: &RunningWorkout, is_unsaved: bool) -> Screen {
    let mut screen = mavie.screen(at);
    screen.go_on_with_workout(phone, is_unsaved, &mavie.now(at));
    screen
}

// Late

#[test]
fn what_was_tracked_without_a_signal_counts_from_when_it_was_done() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 15:00", 10);
    let arrived = mavie.owner("2026-12-25 16:30", SaveWorkout(phone));

    assert_eq!(saved(&mavie, "2026-12-25 16:30"), [Some(10), None, None]);
    assert_eq!(mavie.situation("2026-12-25 17:59"), Workout);
    assert_eq!(mavie.situation("2026-12-25 18:00"), Moved);
    let woken = mavie.alarms_until("2026-12-25 17:30", arrived.next_wake);
    assert!(woken.iter().all(|(_, push)| is_about_another_habit(push)));
}

#[test]
fn one_that_ended_meanwhile_goes_on_if_its_sets_say_that_it_did_not() {
    // With and without a set that was saved in time.
    for is_saved in [false, true] {
        let (mut mavie, mut phone) = training();
        does(&mut phone, &mavie, "2026-12-25 14:10", 10);
        if is_saved {
            mavie.owner("2026-12-25 14:10", SaveWorkout(phone.clone()));
        }
        does(&mut phone, &mavie, "2026-12-25 16:50", 9);
        mavie.event("2026-12-25 17:30", AlarmFired);
        assert_ne!(mavie.situation("2026-12-25 17:30"), Workout);

        mavie.owner("2026-12-25 17:30", SaveWorkout(phone));

        assert_eq!(saved(&mavie, "2026-12-25 17:30"), [Some(10), Some(9), None]);
        assert!(!mavie.screen("2026-12-25 17:30").checked_in);
        // Finished as any other.
        let now = mavie.now("2026-12-25 17:40");
        let finish = finish(1, "2026-12-25");
        mavie.owner("2026-12-25 17:40", finish.clone());
        let screen = mavie.screen_at(&now);
        assert!(screen.checked_in);
        assert!(screen.celebration(&finish, &now, &now).is_some());
    }
}

#[test]
fn what_arrives_days_later_counts_for_its_own_day_without_a_celebration() {
    for is_saved in [false, true] {
        let (mut mavie, mut phone) = training();
        does(&mut phone, &mavie, "2026-12-25 14:10", 10);
        if is_saved {
            mavie.owner("2026-12-25 14:10", SaveWorkout(phone.clone()));
        }
        does(&mut phone, &mavie, "2026-12-25 14:20", 9);
        mavie.event("2026-12-26 09:00", AlarmFired);

        // It can arrive twice.
        for _ in 0..2 {
            let late = mavie.owner("2026-12-27 10:00", SaveWorkout(phone.clone()));
            assert_eq!(late.pushes, []);
            let today = mavie.screen("2026-12-27 10:00");
            assert!(!today.checked_in);
            assert_eq!(today.flowers(), [true, false, false]);
            let its_day = mavie.screen("2026-12-25 23:00");
            assert!(its_day.checked_in);
            assert_eq!(its_day.todays_celebration(), None);
            assert!(!its_day.undo().unwrap().leaves_another);
        }
        // Both sets are the last time of the next one.
        mavie.owner("2026-12-27 11:00", start_with(2, &routine(1)));
        let next = running(
            &mavie.screen("2026-12-27 11:00"),
            &mavie,
            "2026-12-27 11:00",
        );
        assert_eq!(next.unwrap().exercises[0].last_time, Some(set(9)));
    }
}

#[test]
fn what_arrives_late_for_another_day_leaves_the_later_of_today() {
    let (mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    for late in [SaveWorkout(phone), finish(1, "2026-12-25")] {
        let mut mavie = mavie.clone();
        mavie.owner("2026-12-26 18:50", Later);
        mavie.owner("2026-12-26 18:55", late);
        assert_eq!(mavie.situation("2026-12-26 18:55"), Situation::Later);
        assert!(mavie.screen("2026-12-25 23:00").checked_in);
    }
}

#[test]
fn what_arrives_while_another_one_runs_leaves_that_alone() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 16:50", 10);
    // The first is gone at 17:00.
    mavie.owner("2026-12-25 17:30", start_with(2, &routine(2)));
    mavie.owner("2026-12-25 17:40", SaveWorkout(phone.clone()));

    let screen = mavie.screen("2026-12-25 17:40");
    let runs = running(&screen, &mavie, "2026-12-25 17:40").unwrap();
    assert_eq!((runs.id, sets(&runs)), (WorkoutId(2), vec![None; 3]));
    assert!(screen.checked_in);
    // It began before the one that runs, so the turn stays with that.
    assert_eq!(screen.undo().unwrap().action, UndoWorkout(WorkoutId(1)));

    // One without any set is nothing to count.
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 16:50", 10);
    phone = phone.go_to(0);
    corrects(&mut phone, &mavie, "2026-12-25 16:51", 0, None);
    mavie.owner("2026-12-25 17:30", start_with(2, &routine(2)));
    mavie.owner("2026-12-25 17:40", SaveWorkout(phone));
    assert!(!mavie.screen("2026-12-25 17:40").checked_in);
}

#[test]
fn a_late_one_takes_its_place_in_the_turn() {
    let mut mavie = Mavie::new();
    for id in 1..=3 {
        let change = mavie_rules::RoutineChange {
            before: None,
            after: routine(id),
        };
        mavie.owner("2026-12-25 09:00", Action::WriteRoutine(change));
    }
    mavie.owner(START, start_with(1, &routine(1)));
    let mut phone = running(&mavie.screen(START), &mavie, START).unwrap();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    mavie.owner("2026-12-26 10:00", start_with(2, &routine(2)));
    mavie.owner("2026-12-26 10:10", finish(2, "2026-12-26"));
    mavie.owner("2026-12-26 11:00", SaveWorkout(phone));
    let next = mavie.screen("2026-12-26 11:00").next_routine().unwrap().id;
    assert_eq!(next, RoutineId(3));
}

// Two devices

#[test]
fn sets_of_two_devices_come_together_whichever_is_first() {
    let (start, phone) = training();
    let (mut one, mut other) = (phone.clone(), phone);
    does(&mut one, &start, "2026-12-25 14:10", 10);
    other = other.go_to(1);
    does(&mut other, &start, "2026-12-25 14:20", 8);

    for both in [[&one, &other], [&other, &one]] {
        let mut mavie = start.clone();
        for phone in both {
            mavie.owner("2026-12-25 14:30", SaveWorkout(phone.clone()));
        }
        let workout = running(
            &mavie.screen("2026-12-25 14:30"),
            &mavie,
            "2026-12-25 14:30",
        )
        .unwrap();
        assert_eq!(sets(&workout), [Some(10), None, None]);
        assert_eq!(workout.exercises[1].sets[0], Some(set(8)));
    }
}

#[test]
fn the_later_tap_on_a_set_counts_whichever_is_saved_first() {
    let (mut start, mut phone) = training();
    does(&mut phone, &start, "2026-12-25 14:10", 10);
    start.owner("2026-12-25 14:10", SaveWorkout(phone.clone()));
    // One device never saw what the other did.
    for (to, expected) in [(None, None), (Some(7), Some(7))] {
        let (mut early, mut late) = (phone.clone(), phone.clone());
        corrects(&mut early, &start, "2026-12-25 14:20", 0, Some(12));
        corrects(&mut late, &start, "2026-12-25 14:21", 0, to);
        for both in [[&early, &late], [&late, &early]] {
            let mut mavie = start.clone();
            for phone in both {
                mavie.owner("2026-12-25 14:30", SaveWorkout(phone.clone()));
            }
            assert_eq!(saved(&mavie, "2026-12-25 14:30"), [expected, None, None]);
        }
    }
}

#[test]
fn a_set_taken_back_is_not_one_that_the_other_device_never_had() {
    let (mut mavie, phone) = training();
    let (mut one, mut other) = (phone.clone(), phone);
    does(&mut one, &mavie, "2026-12-25 14:10", 10);
    does(&mut one, &mavie, "2026-12-25 14:12", 11);
    mavie.owner("2026-12-25 14:12", SaveWorkout(one.clone()));
    // The other one is empty there, which takes nothing away.
    other = other.go_to(1);
    does(&mut other, &mavie, "2026-12-25 14:20", 8);
    mavie.owner("2026-12-25 14:20", SaveWorkout(other.clone()));
    assert_eq!(
        saved(&mavie, "2026-12-25 14:20"),
        [Some(10), Some(11), None]
    );

    corrects(&mut one, &mavie, "2026-12-25 14:25", 0, None);
    mavie.owner("2026-12-25 14:25", SaveWorkout(one));
    assert_eq!(saved(&mavie, "2026-12-25 14:25"), [None, Some(11), None]);
    // Nor does a request that was long on its way bring it back.
    mavie.owner("2026-12-25 14:26", SaveWorkout(other));
    assert_eq!(saved(&mavie, "2026-12-25 14:26"), [None, Some(11), None]);
}

#[test]
fn a_tap_on_what_the_phone_shows_counts_also_if_its_clock_is_behind() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:30", 10);
    mavie.owner("2026-12-25 14:30", SaveWorkout(phone.clone()));
    corrects(&mut phone, &mavie, "2026-12-25 14:20", 0, Some(12));
    mavie.owner("2026-12-25 14:31", SaveWorkout(phone));
    assert_eq!(saved(&mavie, "2026-12-25 14:31"), [Some(12), None, None]);
}

#[test]
fn a_set_for_one_that_another_device_finished_is_kept_in_it() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    mavie.owner("2026-12-25 14:20", finish(1, "2026-12-25"));
    mavie.owner("2026-12-25 14:30", SaveWorkout(phone));

    // It stays finished, and is still one.
    assert_eq!(mavie.situation("2026-12-25 14:30"), Moved);
    let screen = mavie.screen("2026-12-25 14:30");
    assert!(screen.todays_celebration().is_some());
    let undo = screen.undo().unwrap();
    assert!(undo.deletes_sets && !undo.leaves_another);
}

// Gone on purpose

#[test]
fn a_late_set_brings_back_nothing_that_the_owner_deleted_after_it() {
    let deleted: [&dyn Fn(&mut Mavie); 2] = [
        &|mavie| {
            mavie.owner("2026-12-25 14:20", discard(1));
        },
        &|mavie| {
            mavie.owner("2026-12-25 14:15", finish(1, "2026-12-25"));
            mavie.owner("2026-12-25 14:20", UndoWorkout(WorkoutId(1)));
        },
    ];
    for delete in deleted {
        let (mut mavie, mut phone) = training();
        does(&mut phone, &mavie, "2026-12-25 14:10", 10);
        delete(&mut mavie);
        mavie.owner("2026-12-25 14:21", SaveWorkout(phone.clone()));
        // Nor does its start, if that was long on its way.
        mavie.owner("2026-12-25 14:21", start_with(1, &routine(1)));
        assert_eq!(mavie.situation("2026-12-25 14:21"), Question);

        // But whoever goes on with it on the other device does.
        does(&mut phone, &mavie, "2026-12-25 14:30", 9);
        mavie.owner("2026-12-25 14:31", SaveWorkout(phone));
        assert_eq!(saved(&mavie, "2026-12-25 14:31"), [Some(10), Some(9), None]);
    }
}

#[test]
fn undoing_one_before_its_sets_arrive_deletes_them_too() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    // The phone showed that it ended by itself at 17:10. The backend never heard of a set.
    mavie.owner("2026-12-25 18:00", UndoWorkout(WorkoutId(1)));
    mavie.owner("2026-12-25 18:01", SaveWorkout(phone));
    assert!(!mavie.screen("2026-12-25 18:01").checked_in);
}

#[test]
fn a_set_before_that_brings_nothing_back_also_if_the_clock_of_the_phone_is_ahead() {
    let deleted: [&dyn Fn(&mut Mavie, &RunningWorkout); 2] = [
        &|mavie, phone| {
            mavie.owner("2026-12-25 14:11", phone.discard());
        },
        &|mavie, phone| {
            mavie.owner("2026-12-25 14:11", SaveWorkout(phone.clone()));
            mavie.owner("2026-12-25 14:11", finish(1, "2026-12-25"));
            mavie.owner("2026-12-25 14:11", UndoWorkout(WorkoutId(1)));
        },
    ];
    for delete in deleted {
        // It is ten minutes ahead.
        let (mut mavie, mut phone) = training();
        does(&mut phone, &mavie, "2026-12-25 14:20", 10);
        delete(&mut mavie, &phone);
        mavie.owner("2026-12-25 14:12", SaveWorkout(phone));
        assert_eq!(mavie.situation("2026-12-25 14:12"), Question);
    }
}

// What the phone shows meanwhile

#[test]
fn a_new_screen_goes_on_with_what_the_phone_has() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    let at = "2026-12-25 14:20";
    let shown = |screen: &Screen, at: &str| running(screen, &mavie, at);
    assert_eq!(
        shown(&seen(&mavie, at, &phone, true), at),
        Some(phone.clone())
    );

    // Where the owner went is not saved, and holds until something new is.
    let there = phone.go_to(1);
    assert_eq!(
        shown(&seen(&mavie, at, &there, true), at),
        Some(there.clone())
    );
    let mut other = phone.clone();
    does(&mut other, &mavie, "2026-12-25 14:15", 9);
    let mut later = mavie.clone();
    later.owner("2026-12-25 14:15", SaveWorkout(other.clone()));
    assert_eq!(shown(&seen(&later, at, &there, false), at), Some(other));

    // Another device ended it. What isn't saved goes on until the backend has heard of it.
    mavie.owner(at, discard(1));
    let shown = |is_unsaved| running(&seen(&mavie, at, &phone, is_unsaved), &mavie, at);
    assert_eq!(shown(false), None);
    assert_eq!(shown(true), Some(phone.clone()));

    // Another one runs already.
    mavie.owner(at, start_with(2, &routine(2)));
    let screen = seen(&mavie, at, &phone, true);
    assert_eq!(running(&screen, &mavie, at).unwrap().id, WorkoutId(2));
}

#[test]
fn unsaved_sets_let_one_end_by_itself_without_the_backend_as_with_it() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 15:00", 10);
    // Loaded before the end, and after it.
    for loaded in ["2026-12-25 16:30", "2026-12-25 18:30"] {
        let now = mavie.now("2026-12-25 18:30");
        let kept = seen(&mavie, loaded, &phone, true).after_forgotten(&now);
        let kept = kept.unwrap();
        assert_eq!(kept.situation(&now), Moved);
        mavie.owner("2026-12-25 18:30", SaveWorkout(phone.clone()));
        assert_eq!(mavie.screen_at(&now), kept);
        // Once it counts, it does so once.
        let again = seen(&mavie, "2026-12-25 18:30", &phone, true);
        assert_eq!(again, kept);
        mavie = training().0;
    }
}

/// One that the backend took as ended at 17:10, and that as a phone without a signal has it.
fn wrongly_ended() -> (Mavie, RunningWorkout) {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    mavie.owner("2026-12-25 14:10", SaveWorkout(phone.clone()));
    does(&mut phone, &mavie, "2026-12-25 16:50", 9);
    (mavie, phone)
}

#[test]
fn one_that_the_backend_took_as_ended_goes_on_with_what_is_unsaved() {
    let (mut mavie, phone) = wrongly_ended();
    let at = "2026-12-25 17:20";
    assert_eq!(mavie.situation(at), Moved);

    let screen = seen(&mavie, at, &phone, true);
    assert_eq!(screen.situation(&mavie.now(at)), Workout);
    mavie.owner(at, SaveWorkout(phone.clone()));
    assert_eq!(mavie.screen(at), screen);

    // It ends like any other, once and for all.
    let end = "2026-12-25 19:50";
    let kept = screen.after_forgotten(&mavie.now(end)).unwrap();
    assert_eq!(kept, mavie.screen(end));
    assert_eq!(seen(&mavie, end, &phone, true), kept);

    // If another one runs by then, it did end.
    let (mut mavie, phone) = wrongly_ended();
    mavie.owner(at, start_with(2, &routine(2)));
    assert_eq!(seen(&mavie, at, &phone, true), mavie.screen(at));
}

#[test]
fn discarding_one_that_the_backend_took_as_ended_leaves_nothing_of_it() {
    let (mut mavie, phone) = wrongly_ended();
    let at = "2026-12-25 17:20";
    let discard = phone.discard();
    // If the request is lost, the app must say so.
    assert!(mavie.screen(at).lacks(&discard, &mavie.now(at)));

    // Also if its sets come right after it.
    mavie.owner(at, discard.clone());
    mavie.owner(at, SaveWorkout(phone));
    let screen = mavie.screen(at);
    assert!(!screen.lacks(&discard, &mavie.now(at)));
    assert_eq!(screen.situation(&mavie.now(at)), Question);
    assert!(!screen.checked_in);
}

#[test]
fn a_fresh_screen_tells_whether_late_sets_were_saved() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    let save = SaveWorkout(phone);
    let tapped = mavie.now("2026-12-25 14:10");
    let lacks = |mavie: &Mavie, at: &str| mavie.screen(at).lacks(&save, &tapped);
    assert!(lacks(&mavie, "2026-12-25 14:10"));
    assert!(lacks(&mavie, "2026-12-25 18:00"));
    mavie.owner("2026-12-25 18:00", save.clone());
    assert!(!lacks(&mavie, "2026-12-25 18:00"));
    assert_eq!(mavie.situation("2026-12-25 18:00"), Moved);
    // Another day proves nothing.
    assert!(!lacks(&mavie, "2026-12-26 18:00"));

    let mut mavie = Mavie::new();
    mavie.owner(START, CheckIn(Movement));
    assert!(lacks(&mavie, START));
}

#[test]
fn finishing_one_that_is_gone_and_its_late_sets_are_one_thing_to_undo() {
    let (mut mavie, mut phone) = training();
    does(&mut phone, &mavie, "2026-12-25 14:10", 10);
    // Another device finishes it after 17:00, where the backend knows of no set.
    let finish = finish(1, "2026-12-25");
    let now = mavie.now("2026-12-25 17:20");
    mavie.owner("2026-12-25 17:20", finish.clone());
    let screen = mavie.screen_at(&now);
    assert!(screen.celebration(&finish, &now, &now).is_some());
    mavie.owner("2026-12-25 17:30", SaveWorkout(phone));

    let undo = mavie.screen("2026-12-25 17:30").undo().unwrap();
    assert!(undo.deletes_sets && !undo.leaves_another);
    assert_eq!(mavie.situation("2026-12-25 17:30"), Moved);
    let mut undone = mavie.clone();
    undone.owner("2026-12-25 17:31", undo.action);
    assert!(!undone.screen("2026-12-25 17:31").checked_in);
    // The set is the last time of the next one.
    mavie.owner("2026-12-25 18:00", start_with(2, &routine(1)));
    let next = running(
        &mavie.screen("2026-12-25 18:00"),
        &mavie,
        "2026-12-25 18:00",
    );
    assert_eq!(next.unwrap().exercises[0].last_time, Some(set(10)));
}
