//! Whoever comes back from a Vacation is welcomed and starts anew, whatever was before.

mod common;

use common::{Mavie, SAO_PAULO, answer, set_day, write_fuel};
use jiff::civil::Date;
use mavie_rules::{
    Action::{self, AddBottle, CheckIn, EndVacation, GoOnVacation, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    Message,
    Situation::{self, Comeback, Question, Vacation},
};

// The 24th of December is a Thursday, and so an Office Day, like Mondays and Wednesdays. Fridays,
// Saturdays, Sundays and Tuesdays are Home Days.

const TOKYO: &str = "Asia/Tokyo";

fn day(day: &str) -> Date {
    day.parse().unwrap()
}

fn go_until(back: &str) -> Action {
    GoOnVacation { back: day(back) }
}

/// Mavie in a Lapse since Tuesday the 22nd, after three Home Days without a check-in.
fn in_lapse() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-18 09:00", write_fuel(1, "Serra"));
    assert_eq!(mavie.situation("2026-12-22 09:00"), Comeback);
    mavie
}

/// Mavie with a Vacation from the 24th until the 26th, a Saturday.
fn back_on_the_26th() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 12:00", go_until("2026-12-26"));
    mavie
}

#[test]
fn neither_the_days_away_nor_quiet_ones_before_bring_a_comeback() {
    let mut mavie = in_lapse();
    let away = mavie.owner("2026-12-22 09:00", go_until("2027-01-01"));

    let sent = mavie.alarms_until("2027-01-01 10:30", away.next_wake);

    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1.message, Message::Question);
    assert_eq!(mavie.situation("2027-01-01 12:00"), Question);

    // The same for whoever is back early.
    let mut mavie = in_lapse();
    mavie.owner("2026-12-22 09:00", go_until("2027-01-01"));
    mavie.owner("2026-12-26 09:00", EndVacation);
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn a_lapse_after_it_begins_as_usual() {
    let mut mavie = in_lapse();
    mavie.owner("2026-12-22 09:00", go_until("2026-12-26"));

    // The third Home Day is Tuesday.
    for quiet in ["2026-12-26", "2026-12-27", "2026-12-29"] {
        assert_eq!(mavie.situation(&format!("{quiet} 12:00")), Question);
    }
    assert_eq!(mavie.situation("2027-01-01 12:00"), Comeback);

    // Each Vacation is another clean start.
    mavie.owner("2027-01-01 12:00", go_until("2027-01-02"));
    assert_eq!(mavie.situation("2027-01-02 12:00"), Question);
    assert_eq!(mavie.situation("2027-01-05 12:00"), Question);
    assert_eq!(mavie.situation("2027-01-08 12:00"), Comeback);
}

#[test]
fn turned_off_on_the_day_it_began_it_is_no_clean_start() {
    let mut mavie = in_lapse();
    mavie.owner("2026-12-18 09:00", write_fuel(2, "Praia"));
    let at = "2026-12-22 09:00";
    let note = |mavie: &Mavie| {
        let screen = mavie.screen(at);
        let note = screen.comeback_note(&mavie.now(at));
        note.map(str::to_owned)
    };
    let before = note(&mavie);
    assert!(before.is_some());

    mavie.owner(at, go_until("2026-12-29"));
    assert_eq!(note(&mavie), None);
    mavie.owner(at, EndVacation);

    assert_eq!(mavie.situation(at), Comeback);
    assert_eq!(note(&mavie), before);
}

#[test]
fn nobody_is_absent_during_one_or_right_after_it() {
    // Wednesday the 20th is an Office Day, on which nothing is asked.
    // Two weeks after the day back, or on the first Home Day after that, the Weekly Message comes.
    for (back, question, weekly) in [
        ("2027-01-08", "2027-01-08 10:30", "2027-01-22 10:30"),
        ("2027-01-20", "2027-01-22 10:30", "2027-02-05 10:30"),
    ] {
        let mut mavie = in_lapse();
        let away = mavie.owner("2026-12-22 09:00", go_until(back));

        let sent = mavie.alarms_until("2027-02-28 23:59", away.next_wake);

        let first = |message| {
            let mut sent = sent.iter();
            let first = sent.find(|(_, push)| push.message == message);
            first.map(|(at, _)| at.as_str())
        };
        assert_eq!(sent[0].0[..10], *back);
        assert_eq!(first(Message::Question), Some(question));
        assert_eq!(first(Message::Weekly), Some(weekly));
    }
}

fn is_welcomed(mavie: &Mavie, at: &str) -> bool {
    mavie.screen(at).welcomes_back(&mavie.now(at))
}

#[test]
fn whoever_is_back_is_welcomed_until_the_day_ends() {
    for (back, situation) in [
        ("2026-12-26", Question),
        ("2026-12-28", Situation::OfficeDay),
    ] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 12:00", go_until(back));
        assert!(!is_welcomed(&mavie, "2026-12-25 12:00"));

        let at = |time: &str| format!("{back} {time}");
        assert_eq!(mavie.situation(&at("09:00")), situation);
        assert!(is_welcomed(&mavie, &at("09:00")));
        // Mavie sleeps.
        assert!(!is_welcomed(&mavie, &at("04:30")));
        assert!(!is_welcomed(&mavie, &at("22:00")));
        let next = day(back).tomorrow().unwrap();
        assert!(!is_welcomed(&mavie, &format!("{next} 09:00")));
    }
}

#[test]
fn it_is_said_until_the_situation_changes_and_not_again() {
    let at = "2026-12-26 12:00";
    let office = || set_day("2026-12-26", Office);
    let home = || set_day("2026-12-26", Home);
    // Each of them, taken back.
    let there_and_back: [[Action; 2]; 3] = [
        [answer(Skip), TakeBackSkip],
        [office(), home()],
        [CheckIn(Movement), UndoCheckIn(Movement)],
    ];
    for [there, back] in there_and_back {
        let mut mavie = back_on_the_26th();
        mavie.owner(at, there.clone());
        assert!(!is_welcomed(&mavie, at), "{there:?}");
        mavie.owner(at, back);
        assert_eq!(mavie.situation(at), Question);
        assert!(!is_welcomed(&mavie, at), "{there:?}");
    }

    // The nudges begin at 18:45.
    let mavie = back_on_the_26th();
    assert!(is_welcomed(&mavie, "2026-12-26 18:44"));
    assert!(!is_welcomed(&mavie, "2026-12-26 18:45"));
}

#[test]
fn whatever_else_the_owner_does_leaves_it_there() {
    let mut mavie = back_on_the_26th();
    // Also before Mavie wakes, when nobody could read it.
    mavie.event("2026-12-26 04:30", AppOpened);
    mavie.owner("2026-12-26 04:30", write_fuel(1, "Serra"));
    let at = "2026-12-26 09:00";
    let day = day("2026-12-26");
    mavie.owner(at, AddBottle { day, makes: 1 });
    mavie.owner(at, set_day("2026-12-27", Office));
    mavie.event("2026-12-26 10:30", AlarmFired);

    assert!(is_welcomed(&mavie, "2026-12-26 12:00"));
}

#[test]
fn whoever_ends_it_early_is_welcomed_at_once() {
    for (at, situation) in [
        ("2026-12-26 12:00", Question),
        // After the last slot.
        ("2026-12-26 19:30", Situation::HomeDay),
        ("2026-12-28 12:00", Situation::OfficeDay),
    ] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 12:00", go_until("2027-01-05"));
        mavie.owner(at, EndVacation);
        // Requests are repeated.
        mavie.owner(at, EndVacation);

        assert_eq!(mavie.situation(at), situation);
        assert!(is_welcomed(&mavie, at), "{at}");
        assert!(!is_welcomed(&mavie, "2026-12-29 12:00"));
        assert!(!is_welcomed(&mavie, "2027-01-05 12:00"));
    }
}

#[test]
fn a_vacation_that_never_was_brings_no_welcome_and_takes_none_away() {
    let at = "2026-12-26 12:00";
    let mut mavie = Mavie::new();
    mavie.owner(at, go_until("2026-12-29"));
    mavie.owner(at, EndVacation);
    assert_eq!(mavie.situation(at), Question);
    assert!(!is_welcomed(&mavie, at));

    let mut mavie = back_on_the_26th();
    mavie.owner(at, go_until("2026-12-29"));
    assert!(!is_welcomed(&mavie, at));
    mavie.owner(at, EndVacation);
    assert!(is_welcomed(&mavie, at));
}

#[test]
fn several_vacations_and_a_day_back_that_moves_bring_a_welcome_each() {
    let mut mavie = back_on_the_26th();
    mavie.owner("2026-12-26 12:00", go_until("2027-01-01"));
    mavie.owner("2026-12-27 12:00", go_until("2026-12-29"));

    assert!(is_welcomed(&mavie, "2026-12-29 09:00"));
    mavie.owner("2026-12-29 09:00", answer(Skip));
    mavie.owner("2026-12-29 09:00", go_until("2026-12-30"));
    assert!(is_welcomed(&mavie, "2026-12-30 09:00"));
}

#[test]
fn travelling_around_the_day_back_changes_none_of_it() {
    // It ends where the owner is.
    let mut mavie = in_lapse();
    mavie.owner("2026-12-22 09:00", go_until("2026-12-29"));
    mavie.travel_to(TOKYO);
    let back = "2026-12-29 09:00";
    assert_eq!(mavie.situation(back), Question);
    mavie.owner(back, answer(Skip));

    // There it is still the evening before, and the day back comes again.
    mavie.travel_to(SAO_PAULO);
    let before = "2026-12-28 21:30";
    assert_eq!(mavie.situation(before), Vacation(day("2026-12-29")));
    let there = mavie.event(before, AppOpened);
    assert!(there.pushes.is_empty());
    mavie.owner("2026-12-29 09:00", TakeBackSkip);
    assert_eq!(mavie.situation(back), Question);
    assert!(!is_welcomed(&mavie, back), "it was");
    assert_eq!(mavie.situation("2026-12-30 09:00"), Situation::OfficeDay);
    assert!(!is_welcomed(&mavie, "2026-12-30 09:00"));

    // Whoever goes on there after all has another day back.
    mavie.owner(before, go_until("2027-01-01"));
    assert!(is_welcomed(&mavie, "2027-01-01 09:00"));
    mavie.owner(before, EndVacation);
    assert!(!is_welcomed(&mavie, before), "Mavie sleeps");
    assert_eq!(mavie.situation("2026-12-29 09:00"), Question);
}
