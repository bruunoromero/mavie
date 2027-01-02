//! The Comeback: after three Movement Days without a check-in, Mavie leads with a note of the owner
//! and suggests something tiny.

use crate::common;

use common::{Mavie, clock, free, is_about_another_habit, move_to, with_notes, write_fuel};
use mavie_rules::{
    Action::{CheckIn, DeleteFuel, Skip, TakeBackSkip, UndoCheckIn},
    Event::{AlarmFired, AppOpened},
    FuelId,
    Habit::Movement,
    Message, Page,
    Situation::{Comeback, FreeDay, Moved, Night, Planned, Skipped},
};

// Three Movement Days, from Friday the 25th to Sunday the 27th. The 28th is a free day and the
// 29th a Movement Day, and then come two free days and three Movement Days from Friday the 1st on.

/// Mavie since the evening before the 25th.
fn new() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 20:00", AlarmFired);
    mavie
}

#[test]
fn it_comes_on_the_next_movement_day_after_three_without_a_check_in() {
    let mavie = new();

    assert_eq!(mavie.situation("2026-12-27 09:00"), Planned(clock("19:00")));
    assert_eq!(mavie.situation("2026-12-28 09:00"), FreeDay);
    assert_eq!(mavie.situation("2026-12-29 09:00"), Comeback);
}

#[test]
fn skipped_days_count_and_so_do_those_that_became_movement_days() {
    let mut mavie = new();
    mavie.owner("2026-12-25 09:00", Skip);
    mavie.owner("2026-12-26 09:00", Skip);
    mavie.owner("2026-12-27 09:00", free("2026-12-27"));
    assert_eq!(mavie.situation("2026-12-29 09:00"), Planned(clock("19:00")));

    mavie.owner("2026-12-28 09:00", move_to("2026-12-28", "19:00"));

    assert_eq!(mavie.situation("2026-12-28 09:00"), Planned(clock("19:00")));
    assert_eq!(mavie.situation("2026-12-29 09:00"), Comeback);
}

#[test]
fn a_check_in_ends_the_lapse_also_on_a_free_day() {
    for day in ["2026-12-27", "2026-12-28"] {
        let mut mavie = new();
        mavie.owner(&format!("{day} 09:00"), CheckIn(Movement));

        assert_eq!(
            mavie.situation("2026-12-29 09:00"),
            Planned(clock("19:00")),
            "{day}"
        );
        assert_eq!(
            mavie.situation("2027-01-02 09:00"),
            Planned(clock("19:00")),
            "{day}"
        );
        assert_eq!(mavie.situation("2027-01-03 09:00"), Comeback, "{day}");
    }
}

#[test]
fn it_returns_on_each_movement_day_until_a_check_in() {
    let mut mavie = new();
    mavie.owner("2026-12-29 09:00", Skip);
    assert_eq!(mavie.situation("2026-12-29 09:00"), Skipped);
    mavie.owner("2026-12-29 09:01", TakeBackSkip);
    assert_eq!(mavie.situation("2026-12-29 09:01"), Comeback);
    assert_eq!(mavie.situation("2027-01-01 09:00"), Comeback);

    mavie.owner("2027-01-01 09:00", CheckIn(Movement));
    assert_eq!(mavie.situation("2027-01-01 09:00"), Moved);
    mavie.owner("2027-01-01 09:01", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2027-01-01 09:01"), Comeback);
    mavie.owner("2027-01-01 09:02", CheckIn(Movement));

    assert_eq!(mavie.situation("2027-01-02 09:00"), Planned(clock("19:00")));
}

#[test]
fn it_stands_all_day_until_night() {
    let mut mavie = new();
    for at in ["05:00", "10:45", "12:50", "19:30", "19:59"] {
        assert_eq!(mavie.situation(&format!("2026-12-29 {at}")), Comeback);
    }
    assert_eq!(mavie.situation("2026-12-29 20:00"), Night);

    // Also when today became a Movement Day.
    mavie.owner("2026-12-28 12:00", move_to("2026-12-28", "19:00"));
    assert_eq!(mavie.situation("2026-12-28 12:01"), Comeback);
}

/// The note that the Comeback leads with, if it is one that has a note.
fn note(mavie: &Mavie, local_time: &str) -> Option<String> {
    let screen = mavie.screen(local_time);
    let note = screen.comeback_note(&mavie.now(local_time));
    note.map(str::to_owned)
}

#[test]
fn it_can_offer_a_comeback_without_a_note() {
    assert_eq!(note(&new(), "2026-12-29 09:00"), None);
}

#[test]
fn the_note_of_the_day_is_not_beside_it_and_its_own_note_is_nowhere_else() {
    let mut mavie = with_notes(&["Serra"]);
    let of_day = |mavie: &Mavie, at: &str| {
        let screen = mavie.screen(at);
        screen.note_of_day(&mavie.now(at)).map(str::to_owned)
    };
    assert_eq!(of_day(&mavie, "2026-12-29 09:00"), None);
    assert_eq!(note(&mavie, "2026-12-29 21:00"), None);

    mavie.owner("2026-12-29 09:00", Skip);

    assert_eq!(note(&mavie, "2026-12-29 09:00"), None);
    assert_eq!(of_day(&mavie, "2026-12-29 09:00").as_deref(), Some("Serra"));
    assert_eq!(note(&mavie, "2026-12-27 09:00"), None);
}

#[test]
fn each_time_it_is_another_note_and_the_same_all_day() {
    let mut mavie = with_notes(&["Serra", "Praia", "Rir alto"]);
    for (day, expected) in [
        ("2026-12-29", "Serra"),
        ("2027-01-01", "Praia"),
        ("2027-01-02", "Rir alto"),
        ("2027-01-03", "Serra"),
    ] {
        for at in ["05:00", "09:00", "10:30", "19:15"] {
            let at = format!("{day} {at}");
            assert_eq!(note(&mavie, &at).as_deref(), Some(expected), "at {at}");
            mavie.event(&at, AlarmFired);
        }
    }
}

#[test]
fn todays_note_stays_whatever_the_owner_does_with_others() {
    let mut mavie = with_notes(&["Serra", "Praia"]);

    mavie.event("2026-12-29 09:00", AppOpened);
    assert_eq!(note(&mavie, "2026-12-29 09:01").as_deref(), Some("Serra"));

    // If it is deleted, another one takes its place, and stays too.
    mavie.owner("2026-12-29 09:02", DeleteFuel(FuelId(1)));
    assert_eq!(note(&mavie, "2026-12-29 09:02").as_deref(), Some("Praia"));
    mavie.owner("2026-12-29 09:03", write_fuel(3, "Rir alto"));
    assert_eq!(note(&mavie, "2026-12-29 09:04").as_deref(), Some("Praia"));

    // The first note ever comes at once.
    let mut mavie = new();
    mavie.owner("2026-12-29 09:00", write_fuel(1, "Serra"));
    assert_eq!(note(&mavie, "2026-12-29 09:00").as_deref(), Some("Serra"));
}

/// What goes out about Movement on that day until midnight if the owner does nothing: when, the
/// message and the note.
fn pushes_of(mavie: &mut Mavie, day: &str) -> Vec<(String, Message, Option<String>)> {
    let before = mavie.event(&format!("{day} 09:00"), AlarmFired);
    let sent = mavie.alarms_until(&format!("{day} 23:59"), before.next_wake);
    let about_movement = sent
        .into_iter()
        .filter(|(_, it)| !is_about_another_habit(it));
    let sent = about_movement.map(|(at, push)| {
        assert_eq!(push.opens, Page::Home);
        let at = at.strip_prefix(day).unwrap().trim().to_owned();
        (at, push.message, push.note)
    });
    sent.collect()
}

fn expected(pushes: &[(&str, Message, Option<&str>)]) -> Vec<(String, Message, Option<String>)> {
    let pushes = pushes.iter();
    pushes
        .map(|(at, message, note)| ((*at).to_owned(), *message, note.map(str::to_owned)))
        .collect()
}

#[test]
fn its_push_comes_in_the_morning_with_the_note_of_the_home_and_nudges_offer_little() {
    let mut mavie = with_notes(&["Serra", "Praia"]);
    let led = note(&mavie, "2026-12-29 09:00");
    assert_eq!(led.as_deref(), Some("Serra"));

    assert_eq!(
        pushes_of(&mut mavie, "2026-12-29"),
        expected(&[
            ("10:30", Message::Comeback, Some("Serra")),
            ("18:45", Message::NudgeComeback, None),
            // The notes in nudges take turns of their own.
            ("18:55", Message::NudgeComeback, Some("Serra")),
            ("19:05", Message::NudgeComeback, None),
            ("19:15", Message::NudgeComeback, Some("Praia")),
        ])
    );
    assert_eq!(note(&mavie, "2026-12-29 19:20"), led);
}

#[test]
fn without_notes_the_push_comes_too() {
    let sent = pushes_of(&mut new(), "2026-12-29");
    assert_eq!(sent[0], ("10:30".to_owned(), Message::Comeback, None));
}

#[test]
fn a_long_note_is_shortened_only_in_the_push() {
    let long = "Subir a serra com eles ".repeat(20);
    let mut mavie = with_notes(&[&long]);

    let sent = pushes_of(&mut mavie, "2026-12-29");

    let carried = sent[0].2.as_ref().unwrap();
    assert!(carried.chars().count() <= 160 && carried.ends_with('…'));
    assert_eq!(note(&mavie, "2026-12-29 09:00").unwrap(), long.trim());
}

#[test]
fn whoever_responds_gets_no_more_and_the_next_day_after_a_check_in_is_like_any() {
    for action in [CheckIn(Movement), Skip] {
        let mut mavie = new();
        mavie.owner("2026-12-29 08:00", action);
        assert_eq!(pushes_of(&mut mavie, "2026-12-29"), []);
    }
    let mut mavie = new();
    mavie.owner("2026-12-29 09:30", CheckIn(Movement));
    let sent = pushes_of(&mut mavie, "2027-01-01");
    let messages: Vec<_> = sent.iter().map(|(_, message, _)| *message).collect();
    assert_eq!(
        messages,
        [
            Message::NudgeFirst,
            Message::NudgeBefore,
            Message::NudgeAfter,
            Message::NudgeLast
        ]
    );
}

#[test]
fn it_says_another_time_for_today_until_that_comes() {
    let mut mavie = new();
    let told = |mavie: &Mavie, at| mavie.screen(at).new_time(&mavie.now(at));
    assert_eq!(told(&mavie, "2026-12-29 09:00"), None);

    mavie.owner("2026-12-29 09:00", move_to("2026-12-29", "17:30"));

    assert_eq!(mavie.situation("2026-12-29 09:00"), Comeback);
    assert_eq!(told(&mavie, "2026-12-29 09:00"), Some(clock("17:30")));
    assert_eq!(told(&mavie, "2026-12-29 17:30"), None);
    // On any other day the home names the time anyway.
    mavie.owner("2026-12-29 18:00", CheckIn(Movement));
    mavie.owner("2026-12-30 09:00", move_to("2026-12-30", "17:30"));
    assert_eq!(told(&mavie, "2026-12-30 09:00"), None);
}
