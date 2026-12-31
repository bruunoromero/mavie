//! A Workout, from "Começar" to "Terminar".

use crate::common;

use common::{
    Mavie, SAO_PAULO, TOKYO, answer, day, discard, finish, go_until, is_about_another_habit, pick,
    routine, set_day, start, start_with, write,
};
use mavie_rules::{
    Action::{self, CheckIn, Later, UndoWorkout},
    Answer::Skip,
    DayKind::Office,
    Event::AlarmFired,
    Exercise,
    Habit::Movement,
    Message::{self, NudgeAfter, NudgeLast},
    Mood,
    MovementPlace::{self, Gym, Home, Outside},
    MovementSlot::{AfterWork, Lunch},
    Outcome, Routine, RoutineChange, Screen,
    Situation::{self, GetUp, Moved, Night, OfficeDay, Question, Skipped, Vacation, Workout},
    WayToMeals, WorkoutId,
};

// The 25th is a Friday, a Home Day.

/// Mavie at lunch on that day, with a Workout that began at 12:50, before the slot.
fn at_lunch() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.owner("2026-12-25 12:50", start(1));
    mavie
}

#[test]
fn starting_counts_for_nothing_and_finishing_is_the_check_in() {
    let mut mavie = at_lunch();
    assert_eq!(mavie.situation("2026-12-25 12:50"), Workout);
    assert!(!mavie.screen("2026-12-25 12:50").checked_in);

    mavie.owner("2026-12-25 13:30", finish(1, "2026-12-25"));

    assert_eq!(mavie.situation("2026-12-25 13:30"), Moved);
    let screen = mavie.screen("2026-12-25 13:30");
    assert!(screen.checked_in);
    assert_eq!(screen.flowers(), [true, false, false]);
    assert!(screen.todays_celebration().is_some());
}

#[test]
fn moving_without_the_app_counts_at_once() {
    let mut mavie = Mavie::new();
    let done = mavie.owner("2026-12-25 11:00", CheckIn(Movement));

    assert_eq!(done.pushes, []);
    let screen = mavie.screen("2026-12-25 11:00");
    assert!(screen.checked_in);
    assert!(screen.workout(&mavie.now("2026-12-25 11:00")).is_none());
}

#[test]
fn a_running_one_comes_before_every_other_situation_and_ends_none() {
    let before: [(&str, Vec<Action>, &str, Situation); 6] = [
        ("a question", vec![], "11:00", Question),
        (
            "an Office Day",
            vec![set_day("2026-12-25", Office)],
            "11:00",
            OfficeDay,
        ),
        (
            "a Vacation",
            vec![go_until("2026-12-28")],
            "11:00",
            Vacation(day("2026-12-28")),
        ),
        ("the time to move", vec![pick(Lunch)], "13:00", GetUp(Lunch)),
        ("the night", vec![], "22:30", Night),
        ("a check-in", vec![CheckIn(Movement)], "11:00", Moved),
    ];
    for (name, actions, at, situation) in before {
        let mut mavie = Mavie::new();
        for action in actions {
            mavie.owner("2026-12-25 09:00", action);
        }
        let at = format!("2026-12-25 {at}");
        assert_eq!(mavie.situation(&at), situation, "{name}");

        mavie.owner(&at, start(1));
        assert_eq!(mavie.situation(&at), Workout, "{name}");
        let now = mavie.now(&at);
        assert_eq!(mavie.screen(&at).proposal(&now), None, "{name}");

        mavie.owner(&at, discard(1));
        assert_eq!(mavie.situation(&at), situation, "{name}");
    }
}

#[test]
fn mavie_stays_up_for_one_at_night() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 23:00", start(1));

    let mood = |at: &str| mavie.screen(at).mood(&mavie.now(at));

    assert_eq!(mood("2026-12-26 01:59"), Mood::Ready);
    assert_eq!(mood("2026-12-26 02:00"), Mood::Asleep);
}

#[test]
fn water_and_meals_stay_in_reach() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 22:30", start(1));

    let now = mavie.now("2026-12-25 22:30");
    let screen = mavie.screen_at(&now);
    assert_eq!(screen.way_to_meals(&now), Some(WayToMeals::Answer));
    mavie.owner("2026-12-25 22:31", screen.add_bottle());
    assert_eq!(mavie.screen("2026-12-25 22:31").bottles, 1);
    assert_eq!(mavie.situation("2026-12-25 22:31"), Workout);
}

#[test]
fn starting_takes_back_a_skip_and_ends_a_later() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:00", answer(Skip));
    assert_eq!(mavie.situation("2026-12-25 11:00"), Skipped);
    mavie.owner("2026-12-25 11:01", start(1));
    mavie.owner("2026-12-25 11:02", discard(1));
    assert_eq!(mavie.situation("2026-12-25 11:02"), Question);

    mavie.owner("2026-12-25 11:03", pick(Lunch));
    mavie.owner("2026-12-25 12:50", Later);
    assert_eq!(mavie.situation("2026-12-25 12:51"), Situation::Later);
    mavie.owner("2026-12-25 12:52", start(2));
    mavie.owner("2026-12-25 12:53", discard(2));
    assert_eq!(mavie.situation("2026-12-25 12:53"), GetUp(Lunch));
}

#[test]
fn it_can_start_where_none_runs_also_on_a_day_that_counts() {
    let mut mavie = Mavie::new();
    let can_start = |mavie: &Mavie, at: &str| mavie.screen(at).can_start_workout(&mavie.now(at));
    assert!(can_start(&mavie, "2026-12-25 11:00"));

    mavie.owner("2026-12-25 11:00", start(1));
    assert!(!can_start(&mavie, "2026-12-25 11:01"));
    assert!(can_start(&mavie, "2026-12-25 14:00"));

    mavie.owner("2026-12-25 11:30", finish(1, "2026-12-25"));
    assert!(can_start(&mavie, "2026-12-25 11:31"));
}

// Nudges

#[test]
fn no_nudge_for_movement_comes_while_one_runs() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    let started = mavie.owner("2026-12-25 12:50", start(1));

    assert_eq!(mavie.nudges_of("2026-12-25", started), []);
}

#[test]
fn after_discarding_only_the_nudges_still_to_come_do() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.owner("2026-12-25 12:40", start(1));
    let discarded = mavie.owner("2026-12-25 13:00", discard(1));

    let sent = mavie.nudges_of("2026-12-25", discarded);

    let left = [("13:05", NudgeAfter), ("13:15", NudgeLast)];
    assert_eq!(sent, left.map(|(at, message)| (at.to_owned(), message)));
}

#[test]
fn a_forgotten_one_leaves_the_nudges_after_its_end() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(AfterWork));
    // Until 18:56, one minute after the second.
    let started = mavie.owner("2026-12-25 15:56", start(1));

    let sent = mavie.nudges_of("2026-12-25", started);

    let left = [("19:05", NudgeAfter), ("19:15", NudgeLast)];
    assert_eq!(sent, left.map(|(at, message)| (at.to_owned(), message)));
}

#[test]
fn an_alarm_that_comes_late_brings_no_nudge_into_one() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    // The first nudge has its time at 12:45.
    mavie.owner("2026-12-25 12:46", start(1));

    let late = mavie.event("2026-12-25 12:47", AlarmFired);

    assert_eq!(late.pushes, []);
}

#[test]
fn finishing_ends_the_nudges_of_its_day() {
    let mut mavie = at_lunch();
    let finished = mavie.owner("2026-12-25 12:58", finish(1, "2026-12-25"));

    assert_eq!(mavie.nudges_of("2026-12-25", finished), []);
}

#[test]
fn mavie_does_not_ask_when_the_owner_moves_while_they_do() {
    let mut mavie = Mavie::new();
    let started = mavie.owner("2026-12-25 09:30", start(1));
    let sent = |mut mavie: Mavie, after: Outcome| {
        let sent = mavie.alarms_until("2026-12-25 11:59", after.next_wake);
        sent.into_iter()
            .map(|(_, push)| push.message)
            .collect::<Vec<_>>()
    };
    assert_eq!(sent(mavie.clone(), started), []);

    // The question comes at 10:30.
    let discarded = mavie.owner("2026-12-25 10:00", discard(1));
    assert_eq!(sent(mavie, discarded), [Message::Question]);
}

#[test]
fn a_nudge_for_water_keeps_its_distance_only_from_nudges() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    let started = mavie.owner("2026-12-25 12:30", start(1));

    let sent = mavie.alarms_until("2026-12-25 13:59", started.next_wake);

    // At 13:00 it would give way to those for lunch, which don't come.
    let messages: Vec<_> = sent
        .iter()
        .map(|(at, push)| (at.as_str(), push.message))
        .collect();
    assert_eq!(messages, [("2026-12-25 13:00", Message::WaterMidday)]);
}

// Forgotten

/// Whether it runs at that time, by a new screen and by the one that the app kept.
fn runs(mavie: &Mavie, at: &str, kept: &Screen) -> bool {
    let now = mavie.now(at);
    let runs = mavie.screen_at(&now).workout(&now).is_some();
    assert_eq!(kept.workout(&now).is_some(), runs, "{at}");
    runs
}

#[test]
fn a_forgotten_one_disappears_after_three_hours_without_a_word() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", answer(Skip));
    mavie.owner("2026-12-25 19:10", start(1));
    let kept = mavie.screen("2026-12-25 19:10");
    let looks_again = |at: &str| kept.next_moment(&mavie.now(at));
    let end = mavie.now("2026-12-25 22:10").timestamp();

    assert!(runs(&mavie, "2026-12-25 22:09", &kept));
    assert!(!runs(&mavie, "2026-12-25 22:10", &kept));
    assert_eq!(looks_again("2026-12-25 22:05"), end);

    let at_its_end = mavie.event("2026-12-25 22:10", AlarmFired);
    assert!(at_its_end.pushes.iter().all(is_about_another_habit));
    let screen = mavie.screen("2026-12-25 22:11");
    assert!(!screen.checked_in);
    assert_eq!(screen.flowers(), [false, false, false]);
}

#[test]
fn its_end_is_one_of_the_wake_times() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", CheckIn(Movement));
    mavie.event("2026-12-25 13:00", AlarmFired);
    let started = mavie.owner("2026-12-25 13:30", start(1));
    assert_eq!(mavie.local(started.next_wake), "2026-12-25 16:30");
    let gone = mavie.event("2026-12-25 16:30", AlarmFired);
    // The next one is about Water.
    assert_eq!(mavie.local(gone.next_wake), "2026-12-25 17:00");
}

#[test]
fn it_ends_with_its_day_at_the_latest() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-26 02:30", start(1));
    let kept = mavie.screen("2026-12-26 02:30");

    assert!(runs(&mavie, "2026-12-26 03:59", &kept));
    assert!(!runs(&mavie, "2026-12-26 04:00", &kept));
}

#[test]
fn a_late_alarm_changes_nothing_about_a_forgotten_one() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 14:00", start(1));

    // It was gone at 17:00.
    let late = mavie.event("2026-12-25 23:30", AlarmFired);

    assert!(late.pushes.iter().all(is_about_another_habit));
    // And so another one can start.
    mavie.owner("2026-12-25 23:31", start(2));
    let now = mavie.now("2026-12-25 23:31");
    assert_eq!(
        mavie.screen_at(&now).workout(&now).unwrap().id,
        WorkoutId(2)
    );
}

#[test]
fn it_is_forgotten_at_the_same_moment_in_another_time_zone() {
    let mut mavie = Mavie::new();
    // 04:00 there is an hour and a half away.
    mavie.owner("2026-12-26 02:30", start(1));
    let kept = mavie.screen("2026-12-26 02:30");
    mavie.travel_to(TOKYO);

    assert!(runs(&mavie, "2026-12-26 15:59", &kept));
    assert!(!runs(&mavie, "2026-12-26 16:00", &kept));
}

#[test]
fn it_counts_for_the_day_of_its_start() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 22:00", start(1));
    mavie.travel_to(TOKYO);

    // An hour later, which is the 26th there.
    let finished = mavie.now("2026-12-26 11:00");
    mavie.owner("2026-12-26 11:00", finish(1, "2026-12-25"));

    let screen = mavie.screen_at(&finished);
    assert!(!screen.checked_in);
    assert_eq!(
        screen.celebration(&finish(1, "2026-12-25"), &finished, &finished),
        None
    );
    mavie.travel_to(SAO_PAULO);
    assert!(mavie.screen("2026-12-25 23:00").checked_in);
}

#[test]
fn finishing_one_that_is_gone_by_now_still_counts() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 14:00", start(1));

    // The app showed it until the last moment.
    mavie.owner("2026-12-25 17:00", finish(1, "2026-12-25"));

    assert!(mavie.screen("2026-12-25 17:00").checked_in);
}

// Celebrations

#[test]
fn finishing_is_celebrated_only_if_it_is_saved_in_time() {
    let mut mavie = at_lunch();
    let finish = finish(1, "2026-12-25");
    let tapped = mavie.now("2026-12-25 13:30");
    assert_eq!(
        mavie
            .screen_at(&tapped)
            .celebration(&finish, &tapped, &tapped),
        None
    );
    mavie.owner("2026-12-25 13:30", finish.clone());

    let screen = mavie.screen_at(&tapped);
    let at = |seconds: i64| {
        screen.celebration(
            &finish,
            &tapped,
            &(&tapped + jiff::SignedDuration::from_secs(seconds)),
        )
    };
    assert!(at(10).is_some());
    assert_eq!(at(10), screen.todays_celebration());
    assert_eq!(at(11), None);
    // Starting is nothing to celebrate.
    assert_eq!(screen.celebration(&start(1), &tapped, &tapped), None);
}

// Undoing and repeating

#[test]
fn undoing_leads_back_to_where_the_day_was() {
    let mut mavie = at_lunch();
    mavie.owner("2026-12-25 12:58", finish(1, "2026-12-25"));
    mavie.owner("2026-12-25 12:59", UndoWorkout(WorkoutId(1)));

    assert!(!mavie.screen("2026-12-25 12:59").checked_in);
    assert_eq!(mavie.situation("2026-12-25 12:59"), GetUp(Lunch));
}

#[test]
fn doing_any_of_it_twice_changes_nothing_more() {
    let same = |mavie: &Mavie, at: &str| {
        let now = mavie.now(at);
        let screen = mavie.screen_at(&now);
        (screen.situation(&now), screen)
    };
    let mut mavie = at_lunch();
    // A tap that got lost and is sent again doesn't make it longer.
    let once = same(&mavie, "2026-12-25 13:00");
    mavie.owner("2026-12-25 13:00", start(1));
    assert_eq!(same(&mavie, "2026-12-25 13:00"), once);
    // Neither does one on another device.
    mavie.owner("2026-12-25 13:01", start(2));
    assert_eq!(same(&mavie, "2026-12-25 13:00"), once);

    let mut discarded = mavie.clone();
    discarded.owner("2026-12-25 13:02", discard(1));
    let once = same(&discarded, "2026-12-25 13:02");
    discarded.owner("2026-12-25 13:02", discard(1));
    assert_eq!(same(&discarded, "2026-12-25 13:02"), once);

    mavie.owner("2026-12-25 13:03", finish(1, "2026-12-25"));
    let once = same(&mavie, "2026-12-25 13:03");
    for again in [finish(1, "2026-12-25"), start(1), discard(1)] {
        mavie.owner("2026-12-25 13:04", again);
        assert_eq!(same(&mavie, "2026-12-25 13:03"), once);
    }
}

#[test]
fn a_fresh_screen_tells_which_of_it_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-25 11:00");
    let lacks = |mavie: &Mavie, action: Action| {
        let screen = mavie.screen("2026-12-25 11:01");
        screen.lacks(&action, &tapped)
    };
    let finish = finish(1, "2026-12-25");
    assert!(lacks(&mavie, start(1)));
    assert!(!lacks(&mavie, discard(1)));

    mavie.owner("2026-12-25 11:00", start(1));
    assert!(!lacks(&mavie, start(1)));
    assert!(lacks(&mavie, finish.clone()));
    assert!(lacks(&mavie, discard(1)));

    let mut discarded = mavie.clone();
    discarded.owner("2026-12-25 11:00", discard(1));
    assert!(!lacks(&discarded, discard(1)));

    mavie.owner("2026-12-25 11:00", finish.clone());
    assert!(!lacks(&mavie, finish));
    assert!(!lacks(&mavie, start(1)));
}

#[test]
fn a_new_day_tells_whether_one_of_the_day_before_was_finished() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 22:00", start(1));
    let tapped = mavie.now("2026-12-25 23:00");
    mavie.travel_to(TOKYO);
    let lacks = |mavie: &Mavie| {
        let screen = mavie.screen("2026-12-26 11:00");
        screen.lacks(&finish(1, "2026-12-25"), &tapped)
    };
    assert!(lacks(&mavie));
    mavie.owner("2026-12-26 11:00", finish(1, "2026-12-25"));
    assert!(!lacks(&mavie));
}

// The picture

#[test]
fn the_picture_shows_the_place_that_the_routine_had_when_it_began() {
    let at = "2026-12-25 11:00";
    let mut mavie = Mavie::new();
    mavie.owner(at, start(1));
    assert_eq!(mavie.screen(at).workout_place(), Gym);

    for place in MovementPlace::ALL {
        let mut mavie = Mavie::new();
        let routine = Routine {
            place,
            ..routine(1, &[(Exercise::Plank, Exercise::Plank.amount())])
        };
        mavie.owner(at, write(routine.clone()));
        mavie.owner(at, start_with(1, &routine));
        assert_eq!(mavie.screen(at).workout_place(), place);

        let moved = Routine {
            place: if place == Home { Outside } else { Home },
            ..routine.clone()
        };
        let before = Some(routine);
        let after = moved.clone();
        mavie.owner(at, Action::WriteRoutine(RoutineChange { before, after }));
        assert_eq!(mavie.screen(at).routines.last(), Some(&moved));
        assert_eq!(mavie.screen(at).workout_place(), place);
        mavie.owner(at, Action::DeleteRoutine(moved));
        assert_eq!(mavie.screen(at).workout_place(), place);
    }
}
