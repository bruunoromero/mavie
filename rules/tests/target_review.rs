//! After four full weeks, Mavie may propose two days a week instead of three, once.

mod common;

use common::Mavie;
use jiff::ToSpan;
use mavie_rules::{
    Action::{self, AcceptTheme, CheckIn, InMeeting, Rest, TakeBackSkip},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    Proposal::{self, TwoDays},
    Screen, Setting,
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
    let day: jiff::civil::Date = day.parse().unwrap();
    (day + (days as i64).days()).to_string()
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
fn a_week_with_rest_is_left_out() {
    // The second week would make it half of them.
    for (is_taken_back, last) in [(false, Some(TwoDays)), (true, None)] {
        let mut mavie = lived(&[3]);
        mavie.owner("2027-01-04 08:00", Rest);
        if is_taken_back {
            mavie.owner("2027-01-04 08:01", TakeBackSkip);
        }
        live(&mut mavie, "2027-01-04", &[3, 0, 0]);
        assert_ne!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));
        live(&mut mavie, REVIEW, &[0]);
        let proposal = proposed_on(&mut mavie, "2027-02-01");
        assert_eq!(proposal.filter(|it| *it == TwoDays), last);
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
fn a_theme_waits_for_it() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    // A Comeback, as on any Home Day after that. A new fortnight for Themes begins on Thursday.
    assert_eq!(proposed_on(&mut mavie, "2027-01-31"), None);
    for day in ["2027-02-04", "2027-02-08"] {
        assert_eq!(proposed_on(&mut mavie, day), Some(TwoDays));
    }
    answered(&mut mavie, "2027-02-08 09:00", Setting::THREE_DAYS);
    assert_eq!(proposed_on(&mut mavie, "2027-02-08"), None);
    let theme = proposed_on(&mut mavie, "2027-02-10");
    assert!(matches!(theme, Some(Proposal::Theme(_))));
}

#[test]
fn it_needs_a_calm_home_and_the_owner() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    let at = &format!("{REVIEW} 09:00");
    mavie.event(at, AlarmFired);
    assert_eq!(proposed(&mavie, at), None);

    assert_eq!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));
    // Mavie sleeps.
    assert_eq!(proposed(&mavie, &format!("{REVIEW} 20:00")), None);
    let mut mavie = lived(&[0, 0, 0, 0]);
    mavie.owner("2027-01-29 12:00", CheckIn(Movement));
    mavie.owner("2027-01-30 12:00", InMeeting);
    assert_eq!(proposed(&mavie, "2027-01-30 12:00"), None);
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

/// What the version before stored: the owner last used the app on that day.
fn older(last_used: &str) -> Mavie {
    let check_in = r#"{"habit":"movement","day":"2027-01-08"}"#;
    Mavie::stored(&format!(
        r#"{{"remembers_since":"{FIRST_DAY}","last_used":"{last_used}","check_ins":[{check_in}]}}"#
    ))
}

#[test]
fn weeks_before_this_version_count_if_no_absence_can_be_hidden_in_them() {
    // Every gap was too short for one until then.
    let mut mavie = older("2027-01-06");
    mavie.event("2027-01-07 09:00", AppOpened);
    live(&mut mavie, "2027-01-11", &[0, 0]);
    assert_eq!(proposed_on(&mut mavie, REVIEW), Some(TwoDays));

    // Nobody knows whether there was one before the 11th.
    let mut mavie = older("2027-01-11");
    mavie.event("2027-01-12 09:00", AppOpened);
    live(&mut mavie, "2027-01-18", &[0, 0, 0]);
    assert_ne!(proposed_on(&mut mavie, "2027-02-01"), Some(TwoDays));
    assert_eq!(proposed_on(&mut mavie, "2027-02-08"), Some(TwoDays));

    // One that was still going on is known, also if an alarm was the first to see this version.
    let mut mavie = older("2027-01-06");
    mavie.event("2027-01-22 10:30", AlarmFired);
    mavie.event("2027-01-24 09:00", AppOpened);
    live(&mut mavie, REVIEW, &[0, 0]);
    assert_ne!(proposed_on(&mut mavie, "2027-02-08"), Some(TwoDays));
    assert_eq!(proposed_on(&mut mavie, "2027-02-15"), Some(TwoDays));
}

#[test]
fn an_older_screen_has_none() {
    let mut mavie = lived(&[0, 0, 0, 0]);
    proposed_on(&mut mavie, REVIEW);
    let at = &format!("{REVIEW} 09:00");
    let mut older = serde_json::to_value(mavie.screen(at)).unwrap();
    let field = older.as_object_mut().unwrap().remove("proposes_two_days");
    assert_eq!(field, Some(true.into()));
    let older: Screen = serde_json::from_value(older).unwrap();
    assert_eq!(older.proposal(&mavie.now(at)), None);
    // An answer to something else changes nothing about it.
    let theme = mavie_rules::Theme::NewPlaylist;
    mavie.owner(at, AcceptTheme(theme));
    assert_eq!(proposed(&mavie, at), Some(TwoDays));
}
