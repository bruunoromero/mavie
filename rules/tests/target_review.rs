//! After four full weeks, Mavie may propose two days a week instead of three, once.

use crate::common;

use common::{Mavie, TOKYO, answer, go_until, pick, set_day};
use jiff::ToSpan;
use mavie_rules::{
    Action::{self, CheckIn, EndVacation, Later, SetOff, Shrink, UndoCheckIn},
    Answer::Skip,
    DayKind::Office,
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    MovementSlot::AfterWork,
    Proposal::{self, TwoDays},
    Setting,
    Setting::MovementTarget,
};

// The 24th of December is a Thursday, so the first full week begins with Monday the 28th, and the
// fourth ends with the 24th of January. Mondays are Office Days, and so calm.
const FIRST_DAY: &str = "2026-12-24";
const FIRST_WEEK: &str = "2026-12-28";
const REVIEW: &str = "2027-01-25";

fn proposed(mavie: &Mavie, at: &str) -> Option<Proposal> {
    mavie.screen(at).proposal(&mavie.now(at))
}

/// What Mavie proposes when the owner opens the app at 09:00.
fn proposed_on(mavie: &mut Mavie, day: &str) -> Option<Proposal> {
    let at = format!("{day} 09:00");
    mavie.event(&at, AppOpened);
    proposed(mavie, &at)
}

fn days_after(day: &str, days: usize) -> String {
    (common::day(day) + (days as i64).days()).to_string()
}

/// The owner opens the app each Monday from that one on, and moves on so many days of each week.
/// Tells the Monday after those weeks.
fn live(mavie: &mut Mavie, monday: &str, weeks: &[usize]) -> String {
    let mut monday = monday.to_owned();
    for moved in weeks {
        mavie.event(&format!("{monday} 09:00"), AppOpened);
        // From Sunday back.
        for day in 7 - moved..7 {
            let day = days_after(&monday, day);
            mavie.owner(&format!("{day} 12:00"), CheckIn(Movement));
        }
        monday = days_after(&monday, 7);
    }
    monday
}

/// From a first day on, with that many days of Movement in each full week.
fn lived(weeks: &[usize]) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event(&format!("{FIRST_DAY} 09:00"), AppOpened);
    live(&mut mavie, FIRST_WEEK, weeks);
    mavie
}

fn answered(mavie: &mut Mavie, at: &str, answer: Setting) {
    assert_eq!(proposed(mavie, at), Some(TwoDays));
    mavie.owner(at, Action::Set(answer));
    assert_eq!(proposed(mavie, at), None);
}

#[test]
fn two_days_are_proposed_if_fewer_than_half_of_four_weeks_had_three() {
    let weeks = [
        ([0, 0, 0, 0], true),
        ([2, 2, 2, 2], true),
        ([3, 1, 0, 2], true),
        ([0, 1, 2, 7], true),
        ([3, 0, 0, 3], false),
        ([0, 4, 5, 0], false),
        ([3, 3, 3, 3], false),
    ];
    for (weeks, is_due) in weeks {
        let mut mavie = lived(&weeks);
        let proposal = proposed_on(&mut mavie, REVIEW);
        assert_eq!(proposal == Some(TwoDays), is_due, "{weeks:?}");
    }
}

#[test]
fn it_waits_for_the_end_of_the_fourth_full_week() {
    let mut mavie = lived(&[0, 0, 0]);
    assert_ne!(proposed_on(&mut mavie, "2027-01-18"), Some(TwoDays));
    // A calm Sunday is still in it, and so is the night after.
    let checked_in = lived(&[0, 0, 0, 1]);
    assert_ne!(proposed(&checked_in, "2027-01-24 12:00"), Some(TwoDays));
    mavie.event("2027-01-25 03:59", AppOpened);
    assert_eq!(proposed(&mavie, "2027-01-25 03:59"), None);
    assert_eq!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));

    // A first day that is a Monday begins a full week.
    let mut mavie = Mavie::new();
    live(&mut mavie, FIRST_WEEK, &[0, 0, 0, 0]);
    assert_eq!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));
}

#[test]
fn it_is_decided_once() {
    let mut mavie = lived(&[3, 3, 0, 0]);
    let mut monday = REVIEW.to_owned();
    for _ in 0..10 {
        assert_ne!(proposed_on(&mut mavie, &monday), Some(TwoDays), "{monday}");
        monday = live(&mut mavie, &monday, &[0]);
    }
}

#[test]
fn a_week_with_a_day_to_pass_over_is_left_out() {
    // The second week, from the 4th to the 10th, would make it half of them.
    for (passed_over, is_left_out) in [
        // Before the first full week.
        ("2026-12-27", false),
        ("2027-01-04", true),
        ("2027-01-10", true),
    ] {
        let mut mavie = lived(&[3]);
        mavie.pass_over(passed_over);
        live(&mut mavie, "2027-01-04", &[3, 0, 0]);
        assert_ne!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));
        live(&mut mavie, REVIEW, &[0]);
        let last = proposed_on(&mut mavie, "2027-02-01") == Some(TwoDays);
        assert_eq!(last, is_left_out, "{passed_over}");
    }
}

#[test]
fn every_week_that_a_vacation_touches_is_left_out() {
    // The second week, from the 4th to the 10th, would make it half of them.
    for (from, back, is_left_out) in [
        ("2027-01-04", "2027-01-05", true),
        ("2027-01-06", "2027-01-08", true),
        ("2027-01-10", "2027-01-11", true),
        // Turned off on the day it began.
        ("2027-01-06", "2027-01-06", false),
    ] {
        let mut mavie = lived(&[3]);
        mavie.owner(&format!("{from} 08:00"), go_until("2027-01-20"));
        mavie.owner(&format!("{back} 08:00"), EndVacation);
        live(&mut mavie, "2027-01-04", &[3, 0, 0]);
        let proposal = proposed_on(&mut mavie, REVIEW);
        assert_ne!(proposal, Some(TwoDays), "{from}");
        live(&mut mavie, REVIEW, &[0]);
        let is_due = proposed_on(&mut mavie, "2027-02-01") == Some(TwoDays);
        assert_eq!(is_due, is_left_out, "{from} until {back}");
    }
}

#[test]
fn the_weeks_around_several_vacations_count() {
    // From a Friday until a Monday three weeks later, and used again only that Wednesday.
    let mut mavie = lived(&[0]);
    mavie.owner("2027-01-08 09:00", go_until("2027-01-25"));
    mavie.event("2027-01-27 09:00", AppOpened);
    live(&mut mavie, "2027-02-01", &[0]);
    // And one more, which leaves out a single week.
    mavie.owner("2027-02-10 09:00", go_until("2027-02-11"));
    assert_ne!(proposed_on(&mut mavie, "2027-02-15"), Some(TwoDays));
    live(&mut mavie, "2027-02-15", &[0]);

    assert_eq!(proposed_on(&mut mavie, "2027-02-22"), Some(TwoDays));
}

#[test]
fn a_vacation_holds_it_back_also_after_a_check_in() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    mavie.owner(&format!("{REVIEW} 08:00"), go_until("2027-02-08"));
    for day in [REVIEW, "2027-01-26", "2027-01-27"] {
        assert_eq!(proposed_on(&mut mavie, day), None, "{day}");
        let at = format!("{day} 12:00");
        mavie.owner(&at, CheckIn(Movement));
        assert_eq!(proposed(&mavie, &at), None, "{day}");
    }

    // None of its three days is used up.
    for day in ["2027-02-08", "2027-02-10", "2027-02-15"] {
        assert_eq!(proposed_on(&mut mavie, day), Some(TwoDays), "{day}");
    }
}

#[test]
fn weeks_that_an_absence_touches_are_left_out() {
    // Last used on Wednesday the 6th, and again on a Wednesday two weeks later, or a day sooner.
    for (back, is_due_on) in [("2027-01-20", "2027-02-15"), ("2027-01-19", REVIEW)] {
        let mut mavie = lived(&[0]);
        mavie.event("2027-01-06 09:00", AppOpened);
        mavie.event("2027-01-12 09:00", AlarmFired);
        mavie.event(&format!("{back} 12:00"), AppOpened);
        for monday in ["2027-01-25", "2027-02-01", "2027-02-08", "2027-02-15"] {
            let is_due = proposed_on(&mut mavie, monday) == Some(TwoDays);
            assert_eq!(is_due, monday == is_due_on, "{back}, {monday}");
            if is_due {
                break;
            }
        }
    }

    // Used on the Sunday before and from the Monday after on: those weeks were lived in full.
    let mut mavie = lived(&[0]);
    mavie.event("2027-01-10 09:00", AppOpened);
    live(&mut mavie, "2027-01-25", &[0]);
    assert_ne!(proposed_on(&mut mavie, "2027-02-01"), Some(TwoDays));
    assert_eq!(proposed_on(&mut mavie, "2027-02-08"), Some(TwoDays));
}

#[test]
fn either_answer_ends_it_for_good() {
    let at = &format!("{REVIEW} 09:00");
    for (answer, flowers) in [(Setting::TWO_DAYS, 2), (Setting::THREE_DAYS, 3)] {
        let mut mavie = lived(&[0, 0, 0, 0]);
        proposed_on(&mut mavie, REVIEW);
        let tapped = mavie.now(at);
        assert!(mavie.screen(at).lacks(&Action::Set(answer), &tapped));
        answered(&mut mavie, at, answer);
        assert!(!mavie.screen(at).lacks(&Action::Set(answer), &tapped));
        // Also if the request is repeated.
        mavie.owner(at, Action::Set(answer));

        assert_eq!(mavie.screen(at).flowers().len(), flowers);
        assert_eq!(proposed_on(&mut mavie, REVIEW), None);
        let mut monday = REVIEW.to_owned();
        for _ in 0..10 {
            assert_ne!(proposed_on(&mut mavie, &monday), Some(TwoDays));
            monday = live(&mut mavie, &monday, &[0]);
        }
    }
}

#[test]
fn it_stands_on_three_days_at_most() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    assert_eq!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));
    mavie.event("2027-01-25 19:00", AppOpened);
    assert_eq!(proposed(&mavie, "2027-01-25 19:00"), Some(TwoDays));
    // Home Days in between have a Comeback.
    assert_eq!(proposed_on(&mut mavie, "2027-01-26"), None);
    assert_eq!(proposed_on(&mut mavie, "2027-01-27"), Some(TwoDays));
    assert_eq!(proposed_on(&mut mavie, "2027-02-10"), Some(TwoDays));
    for day in ["2027-02-11", "2027-02-15", "2027-03-15"] {
        assert_ne!(proposed_on(&mut mavie, day), Some(TwoDays), "{day}");
    }
    assert_eq!(mavie.screen("2027-03-15 09:00").flowers().len(), 3);
}

#[test]
fn it_needs_a_calm_home_and_the_owner() {
    let at = &format!("{REVIEW} 09:00");
    let mut mavie = lived(&[0, 0, 0, 0]);
    mavie.event(at, AlarmFired);
    assert_eq!(proposed(&mavie, at), None);

    assert_eq!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));
    // Mavie sleeps.
    assert_eq!(proposed(&mavie, &format!("{REVIEW} 20:00")), None);

    // The 30th is a Saturday, and so a Home Day. The check-in the day before keeps a Comeback away.
    let day = "2027-01-30";
    let mut lapsed = lived(&[0, 0, 0, 0]);
    assert_eq!(proposed_on(&mut lapsed, day), None, "a Comeback");
    let mut mavie = lived(&[0, 0, 0, 0]);
    mavie.owner("2027-01-29 21:00", CheckIn(Movement));
    let opened_after = |time: &str, actions: &[Action]| {
        let at = format!("{day} {time}");
        let mut mavie = mavie.clone();
        for action in actions {
            mavie.owner(&at, action.clone());
        }
        mavie.event(&at, AppOpened);
        proposed(&mavie, &at)
    };
    let busy: [(&str, &[Action]); 7] = [
        ("04:30", &[]),
        ("18:45", &[]),
        ("20:00", &[]),
        ("20:01", &[CheckIn(Movement)]),
        ("12:00", &[SetOff]),
        ("12:00", &[Shrink]),
        ("12:00", &[Later]),
    ];
    for (time, actions) in busy {
        assert_eq!(opened_after(time, actions), None, "{time} {actions:?}");
    }
    let calm: [&[Action]; 5] = [
        &[],
        &[pick(AfterWork)],
        &[answer(Skip)],
        &[CheckIn(Movement)],
        &[set_day(day, Office)],
    ];
    for actions in calm {
        assert_eq!(opened_after("12:00", actions), Some(TwoDays), "{actions:?}");
    }
}

#[test]
fn an_answer_that_brings_a_calm_home_brings_it_too_and_what_matters_more_hides_it() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    mavie.owner("2027-01-29 21:00", CheckIn(Movement));
    mavie.event("2027-01-30 18:50", AppOpened);
    assert_eq!(proposed(&mavie, "2027-01-30 18:50"), None);
    mavie.owner("2027-01-30 18:51", CheckIn(Movement));
    assert_eq!(proposed(&mavie, "2027-01-30 18:51"), Some(TwoDays));

    mavie.owner("2027-01-30 18:52", UndoCheckIn(Movement));
    assert_eq!(proposed(&mavie, "2027-01-30 18:52"), None);
    mavie.owner("2027-01-30 18:53", CheckIn(Movement));
    assert_eq!(proposed(&mavie, "2027-01-30 18:53"), Some(TwoDays));
}

#[test]
fn travelling_back_a_day_brings_no_other() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    mavie.travel_to(TOKYO);
    assert_eq!(proposed_on(&mut mavie, "2027-01-26"), None, "a Comeback");
    assert_eq!(proposed_on(&mut mavie, "2027-01-27"), Some(TwoDays));
    mavie.travel_to(common::SAO_PAULO);
    // The 25th would have had one, if the 27th hadn't.
    assert_eq!(proposed_on(&mut mavie, REVIEW), None);
    assert_eq!(proposed_on(&mut mavie, "2027-01-28"), Some(TwoDays));
}

#[test]
fn whoever_chose_a_target_is_never_asked() {
    for target in [2, 3, 5] {
        let mut mavie = lived(&[0, 0]);
        mavie.owner("2027-01-11 12:00", Action::Set(MovementTarget(target)));
        live(&mut mavie, "2027-01-11", &[0, 0]);
        assert_ne!(proposed_on(&mut mavie, REVIEW), Some(TwoDays), "{target}");
    }

    // Also in the settings, while it stands.
    let mut mavie = lived(&[0, 0, 0, 0]);
    proposed_on(&mut mavie, REVIEW);
    answered(&mut mavie, "2027-01-25 09:01", MovementTarget(4));
}
