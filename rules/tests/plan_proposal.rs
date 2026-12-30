//! On a calm day, Mavie proposes once to make a Workout Plan.

use crate::common;

use common::{Mavie, go_until, pick, set_day, start};
use mavie_rules::{
    Action::{self, AnswerPlanProposal, CheckIn, DeleteRoutine, WriteRoutine},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, AppOpened},
    Exercise,
    Habit::Movement,
    MovementSlot::AfterWork,
    Proposal::{self, TwoDays, WorkoutPlan},
    Routine, RoutineChange, RoutineId,
};

// A Friday, and so a Home Day.
const DAY: &str = "2026-12-25";
const AT: &str = "2026-12-25 09:00";

fn proposed(mavie: &Mavie, at: &str) -> Option<Proposal> {
    mavie.screen(at).proposal(&mavie.now(at))
}

/// What Mavie proposes once the owner opened the app.
fn opened(mavie: &mut Mavie, at: &str) -> Option<Proposal> {
    mavie.event(at, AppOpened);
    proposed(mavie, at)
}

/// Makes a Routine at that time, for hard days or not.
fn make(mavie: &mut Mavie, at: &str, is_tiny: bool) -> Routine {
    let mut draft = mavie
        .screen(at)
        .new_routine(RoutineId(7), |letters| format!("Ficha {letters}"));
    draft.toggle(&Exercise::Lunge);
    let after = Routine {
        is_tiny,
        ..draft.wanted()
    };
    let change = RoutineChange {
        before: None,
        after: after.clone(),
    };
    mavie.owner(at, WriteRoutine(change));
    after
}

#[test]
fn a_plan_is_proposed_on_one_day_only_also_without_an_answer() {
    let mut mavie = Mavie::new();
    assert_eq!(opened(&mut mavie, AT), Some(WorkoutPlan));
    assert_eq!(
        opened(&mut mavie, "2026-12-25 12:00"),
        Some(WorkoutPlan),
        "until its day ends"
    );
    // Office Days too, which are the calmest.
    for day in ["2026-12-26", "2026-12-28", "2027-01-04", "2027-06-07"] {
        let at = format!("{day} 09:00");
        assert_ne!(opened(&mut mavie, &at), Some(WorkoutPlan), "{day}");
    }
}

#[test]
fn either_answer_ends_it_and_repeating_it_is_harmless() {
    let mut mavie = Mavie::new();
    opened(&mut mavie, AT);
    let tapped = mavie.now(AT);
    assert!(mavie.screen(AT).lacks(&AnswerPlanProposal, &tapped));
    for _ in 0..2 {
        mavie.owner(AT, AnswerPlanProposal);
        assert_eq!(proposed(&mavie, AT), None);
        assert!(!mavie.screen(AT).lacks(&AnswerPlanProposal, &tapped));
    }
    assert_eq!(opened(&mut mavie, "2026-12-25 12:00"), None);
    assert_eq!(opened(&mut mavie, "2026-12-26 09:00"), None);
}

#[test]
fn it_comes_only_while_there_is_no_routine_but_tiny_ones() {
    for (is_tiny, expected) in [(true, Some(WorkoutPlan)), (false, None)] {
        let mut mavie = Mavie::new();
        // Mavie sleeps, and proposes nothing yet.
        make(&mut mavie, "2026-12-25 04:30", is_tiny);
        assert_eq!(opened(&mut mavie, AT), expected, "{is_tiny}");
    }
    // Whoever deleted all of them needs none either.
    let mut mavie = Mavie::new();
    for tiny in mavie.screen(AT).routines {
        mavie.owner("2026-12-25 04:30", DeleteRoutine(tiny));
    }
    assert_eq!(opened(&mut mavie, AT), Some(WorkoutPlan));
}

#[test]
fn making_a_routine_ends_it_for_good() {
    // Before it came, and while it stands.
    for made_at in ["2026-12-25 04:30", "2026-12-25 09:05"] {
        let mut mavie = Mavie::new();
        opened(&mut mavie, "2026-12-25 04:20");
        if made_at > AT {
            assert_eq!(opened(&mut mavie, AT), Some(WorkoutPlan));
        }
        make(&mut mavie, made_at, true);
        let routine = mavie.screen(made_at).routines.pop().unwrap();
        // Ordinary from now on.
        let change = RoutineChange {
            before: Some(routine.clone()),
            after: Routine {
                is_tiny: false,
                ..routine
            },
        };
        let made = change.after.clone();
        mavie.owner(made_at, WriteRoutine(change));
        let later = "2026-12-25 09:10";
        assert_eq!(opened(&mut mavie, later), None, "{made_at}");
        mavie.owner(later, DeleteRoutine(made));
        for at in [later, "2026-12-26 09:00", "2026-12-28 09:00"] {
            assert_eq!(opened(&mut mavie, at), None, "{made_at}, {at}");
        }
    }
}

#[test]
fn it_waits_for_a_calm_home_and_the_owner() {
    let mut mavie = Mavie::new();
    mavie.event(AT, AlarmFired);
    assert_eq!(proposed(&mavie, AT), None, "no use of the app");

    let busy: [(&str, &[Action]); 5] = [
        ("04:30", &[]),
        ("19:30", &[pick(AfterWork)]),
        ("12:00", &[Action::Later]),
        ("12:00", &[start(1)]),
        ("12:00", &[go_until("2026-12-28"), CheckIn(Movement)]),
    ];
    for (time, actions) in busy {
        let mut mavie = Mavie::new();
        let at = format!("{DAY} {time}");
        for action in actions {
            mavie.owner(&at, action.clone());
        }
        assert_eq!(opened(&mut mavie, &at), None, "{time} {actions:?}");
        // It isn't used up.
        mavie.owner("2026-12-28 08:00", Action::EndVacation);
        let monday = opened(&mut mavie, "2026-12-28 09:00");
        assert_eq!(monday, Some(WorkoutPlan), "{time} {actions:?}");
    }
    for action in [pick(AfterWork), Action::Answer(Skip), CheckIn(Movement)] {
        let mut mavie = Mavie::new();
        mavie.owner(AT, action.clone());
        assert_eq!(proposed(&mavie, AT), Some(WorkoutPlan), "{action:?}");
    }
}

#[test]
fn it_never_comes_in_a_comeback() {
    // The first event is an alarm, so three quiet Home Days go by without a proposal: the 25th
    // to the 27th. Monday is an Office Day, and Tuesday a Home Day.
    let mut lapsed = Mavie::new();
    lapsed.event("2026-12-25 09:00", AlarmFired);
    let tuesday = "2026-12-29 09:00";
    for action in [pick(AfterWork), Action::Answer(Skip), CheckIn(Movement)] {
        let mut mavie = lapsed.clone();
        assert_eq!(opened(&mut mavie, tuesday), None);
        // It still is one, although the home shows something else.
        mavie.owner(tuesday, action.clone());
        assert_eq!(proposed(&mavie, tuesday), None, "{action:?}");
    }

    // One that came on an Office Day gives way once the owner stays at home.
    let mut mavie = lapsed.clone();
    let monday = "2026-12-28 09:00";
    assert_eq!(opened(&mut mavie, monday), Some(WorkoutPlan));
    mavie.owner(monday, set_day("2026-12-28", Home));
    mavie.owner(monday, Action::Answer(Skip));
    assert_eq!(proposed(&mavie, monday), None);
    mavie.owner(monday, set_day("2026-12-28", Office));
    assert_eq!(proposed(&mavie, monday), Some(WorkoutPlan));
}

#[test]
fn two_days_a_week_come_first_and_have_their_day_alone() {
    // Four full weeks without Movement, and no use on a calm day before the Monday after them.
    let mut mavie = Mavie::new();
    for week in ["2026-12-28", "2027-01-04", "2027-01-11", "2027-01-18"] {
        mavie.event(&format!("{week} 04:30"), AppOpened);
    }
    mavie.event("2027-01-24 04:30", AppOpened);
    let review = "2027-01-25 09:00";
    assert_eq!(opened(&mut mavie, review), Some(TwoDays));
    mavie.owner(review, Action::Set(mavie_rules::Setting::TWO_DAYS));
    assert_eq!(opened(&mut mavie, "2027-01-25 12:00"), None);
    // Wednesday is the next Office Day.
    assert_eq!(opened(&mut mavie, "2027-01-27 09:00"), Some(WorkoutPlan));
}
