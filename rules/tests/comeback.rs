//! The Comeback: after three Home Days without a check-in, Mavie leads with a note of the owner
//! and suggests something tiny.

mod common;

use common::{Mavie, answer, is_about_another_habit, mark, set_day, with_notes, write_fuel};
use mavie_rules::{
    Action::{CheckIn, DeleteFuel, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::AlarmFired,
    FuelId,
    Habit::Movement,
    Message, Page,
    Situation::{Comeback, Night, OfficeDay, Question, Skipped, Started},
};

// Three Home Days, from Friday the 25th to Sunday the 27th. The 28th is an Office Day and the
// 29th a Home Day, and then come two Office Days and three Home Days from Friday the 1st on.

/// Mavie since the evening before the 25th.
fn new() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 20:00", AlarmFired);
    mavie
}

#[test]
fn it_comes_on_the_next_home_day_after_three_without_a_check_in() {
    let mavie = new();

    assert_eq!(mavie.situation("2026-12-27 09:00"), Question);
    assert_eq!(mavie.situation("2026-12-28 09:00"), OfficeDay);
    assert_eq!(mavie.situation("2026-12-29 09:00"), Comeback);
}

#[test]
fn skipped_days_count_and_so_do_those_that_became_home_days() {
    let mut mavie = new();
    mavie.owner("2026-12-25 09:00", answer(Skip));
    mavie.owner("2026-12-26 09:00", answer(Skip));
    mavie.owner("2026-12-27 09:00", set_day("2026-12-27", Office));
    assert_eq!(mavie.situation("2026-12-29 09:00"), Question);

    mavie.owner("2026-12-28 09:00", set_day("2026-12-28", Home));

    assert_eq!(mavie.situation("2026-12-28 09:00"), Question);
    assert_eq!(mavie.situation("2026-12-29 09:00"), Comeback);
}

#[test]
fn days_to_pass_over_neither_count_nor_end_a_lapse() {
    let mut mavie = new();
    mavie.pass_over("2026-12-25");
    mavie.pass_over("2026-12-26");
    assert_eq!(mavie.situation("2026-12-29 09:00"), Question);

    mavie.pass_over("2026-12-29");
    // Only the 27th and the 1st count until then.
    assert_eq!(mavie.situation("2027-01-02 09:00"), Question);
    assert_eq!(mavie.situation("2027-01-03 09:00"), Comeback);
}

#[test]
fn a_day_to_pass_over_is_no_clean_start_and_brings_no_welcome() {
    // The 25th to the 27th are a Lapse whatever comes after them.
    for (passed_over, today) in [
        ("2026-12-28", "2026-12-29"),
        ("2026-12-29", "2026-12-29"),
        ("2027-01-01", "2027-01-02"),
    ] {
        let mut mavie = new();
        mavie.pass_over(passed_over);
        let at = format!("{today} 09:00");

        assert_eq!(mavie.situation(&at), Comeback, "{passed_over}");
        assert!(!mavie.screen(&at).welcomes_back(&mavie.now(&at)));
    }
    // Nor where there is room for a welcome.
    let mut mavie = new();
    mavie.pass_over("2026-12-25");
    for at in ["2026-12-25 09:00", "2026-12-26 09:00"] {
        assert_eq!(mavie.situation(at), Question);
        assert!(!mavie.screen(at).welcomes_back(&mavie.now(at)));
    }
}

#[test]
fn a_check_in_ends_the_lapse_also_on_an_office_day() {
    for day in ["2026-12-27", "2026-12-28"] {
        let mut mavie = new();
        mavie.owner(&format!("{day} 09:00"), CheckIn(Movement));

        assert_eq!(mavie.situation("2026-12-29 09:00"), Question, "{day}");
        assert_eq!(mavie.situation("2027-01-02 09:00"), Question, "{day}");
        assert_eq!(mavie.situation("2027-01-03 09:00"), Comeback, "{day}");
    }
}

#[test]
fn it_returns_on_each_home_day_until_a_check_in() {
    let mut mavie = new();
    mavie.owner("2026-12-29 09:00", answer(Skip));
    assert_eq!(mavie.situation("2026-12-29 09:00"), Skipped);
    mavie.owner("2026-12-29 09:01", TakeBackSkip);
    assert_eq!(mavie.situation("2026-12-29 09:01"), Comeback);
    assert_eq!(mavie.situation("2027-01-01 09:00"), Comeback);

    mavie.owner("2027-01-01 09:00", CheckIn(Movement));
    assert_eq!(mavie.situation("2027-01-01 09:00"), Started);
    mavie.owner("2027-01-01 09:01", UndoCheckIn(Movement));
    assert_eq!(mavie.situation("2027-01-01 09:01"), Comeback);
    mavie.owner("2027-01-01 09:02", CheckIn(Movement));

    assert_eq!(mavie.situation("2027-01-02 09:00"), Question);
}

#[test]
fn it_stands_all_day_until_night() {
    let mut mavie = new();
    for at in ["05:00", "10:45", "12:50", "19:30", "19:59"] {
        assert_eq!(mavie.situation(&format!("2026-12-29 {at}")), Comeback);
    }
    assert_eq!(mavie.situation("2026-12-29 20:00"), Night);

    // Also when today became a Home Day after the last slot.
    mavie.owner("2026-12-28 19:30", set_day("2026-12-28", Home));
    assert_eq!(mavie.situation("2026-12-28 19:31"), Comeback);
}

/// The note that the Comeback leads with, if it is one that has a note.
fn note(mavie: &Mavie, local_time: &str) -> Option<String> {
    let screen = mavie.screen(local_time);
    let note = screen.comeback_note(&mavie.now(local_time));
    note.map(str::to_owned)
}

#[test]
fn it_leads_with_a_strong_note_or_any_if_none_is_strong() {
    let three = ["Serra", "Praia", "Rir alto"];
    for (strong, expected) in [(&[2][..], "Praia"), (&[3], "Rir alto"), (&[], "Serra")] {
        let mavie = with_notes(&three, strong);
        let led = note(&mavie, "2026-12-29 09:00");
        assert_eq!(led.as_deref(), Some(expected), "{strong:?} are strong");
    }
    assert_eq!(note(&new(), "2026-12-29 09:00"), None);
}

#[test]
fn the_note_of_the_day_is_not_beside_it_and_its_own_note_is_nowhere_else() {
    let mut mavie = with_notes(&["Serra"], &[]);
    let of_day = |mavie: &Mavie, at: &str| {
        let screen = mavie.screen(at);
        screen.note_of_day(&mavie.now(at)).map(str::to_owned)
    };
    assert_eq!(of_day(&mavie, "2026-12-29 09:00"), None);
    assert_eq!(note(&mavie, "2026-12-29 21:00"), None);

    mavie.owner("2026-12-29 09:00", answer(Skip));

    assert_eq!(note(&mavie, "2026-12-29 09:00"), None);
    assert_eq!(of_day(&mavie, "2026-12-29 09:00").as_deref(), Some("Serra"));
    assert_eq!(note(&mavie, "2026-12-27 09:00"), None);
}

#[test]
fn each_time_it_is_another_strong_note_and_the_same_all_day() {
    let mut mavie = with_notes(&["Serra", "Praia", "Rir alto"], &[1, 3]);
    for (day, expected) in [
        ("2026-12-29", "Serra"),
        ("2027-01-01", "Rir alto"),
        ("2027-01-02", "Serra"),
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
    let mut mavie = with_notes(&["Serra", "Praia"], &[]);

    mavie.owner("2026-12-29 09:00", mark(FuelId(2), true));
    assert_eq!(note(&mavie, "2026-12-29 09:01").as_deref(), Some("Serra"));

    // If it is deleted, another one takes its place, and stays too.
    mavie.owner("2026-12-29 09:02", DeleteFuel(FuelId(1)));
    assert_eq!(note(&mavie, "2026-12-29 09:02").as_deref(), Some("Praia"));
    mavie.owner("2026-12-29 09:03", write_fuel(3, "Rir alto"));
    mavie.owner("2026-12-29 09:03", mark(FuelId(3), true));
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
        assert!(push.is_declarative());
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
fn its_push_replaces_the_question_with_the_note_of_the_home_and_nudges_offer_little() {
    let mut mavie = with_notes(&["Serra", "Praia"], &[2]);
    let led = note(&mavie, "2026-12-29 09:00");
    assert_eq!(led.as_deref(), Some("Praia"));

    assert_eq!(
        pushes_of(&mut mavie, "2026-12-29"),
        expected(&[
            ("10:30", Message::Comeback, Some("Praia")),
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
    let mut mavie = with_notes(&[&long], &[]);

    let sent = pushes_of(&mut mavie, "2026-12-29");

    let carried = sent[0].2.as_ref().unwrap();
    assert!(carried.chars().count() <= 160 && carried.ends_with('…'));
    assert_eq!(note(&mavie, "2026-12-29 09:00").unwrap(), long.trim());
}

#[test]
fn whoever_responds_gets_no_more_and_the_next_day_after_a_check_in_is_like_any() {
    for action in [CheckIn(Movement), answer(Skip)] {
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
            Message::Question,
            Message::NudgeFirst,
            Message::NudgeBefore,
            Message::NudgeAfter,
            Message::NudgeLast
        ]
    );
}
