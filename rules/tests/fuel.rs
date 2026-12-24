//! The owner's notes to themselves about why they are doing this.

mod common;

use common::Mavie;
use mavie_rules::{
    Action::{self, DeleteFuel, MarkFuel, RestoreFuel, WriteFuel},
    Event, Fuel, FuelEntry, FuelId,
    FuelRefusal::{Blank, Full, TooLong},
    Screen,
};

const FIRST: FuelId = FuelId(1);
const SECOND: FuelId = FuelId(2);

fn note(id: FuelId, text: &str) -> Fuel {
    Fuel {
        id,
        text: text.to_owned(),
    }
}

fn write(id: FuelId, text: &str) -> Action {
    WriteFuel(note(id, text))
}

fn mark(id: FuelId, strong: bool) -> Action {
    MarkFuel { id, strong }
}

/// The text of the notes marked as strong, in the order of the list.
fn strong(screen: &Screen) -> Vec<&str> {
    let text = |entry| match entry {
        &FuelEntry::Note {
            ref fuel,
            strong: true,
        } => Some(fuel.text.as_str()),
        _ => None,
    };
    screen.fuel.iter().filter_map(text).collect()
}

/// The notes as listed, with a deleted one in brackets.
fn listed(screen: &Screen) -> Vec<&str> {
    let text = |entry| match entry {
        &FuelEntry::Deleted(_) => "[deleted]",
        FuelEntry::Note { fuel, .. } => fuel.text.as_str(),
    };
    screen.fuel.iter().map(text).collect()
}

#[test]
fn notes_stay_and_the_newest_comes_first() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra sem parar"));
    mavie.owner("2026-12-24 12:00", write(SECOND, "Brincar no chão"));

    assert_eq!(
        listed(&mavie.screen("2027-03-01 11:00")),
        ["Brincar no chão", "Subir a serra sem parar"]
    );
}

#[test]
fn a_note_sent_twice_is_one_note() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Brincar no chão"));
    mavie.owner("2026-12-24 11:01", write(FIRST, "Brincar no chão"));

    assert_eq!(
        listed(&mavie.screen("2026-12-24 11:01")),
        ["Brincar no chão"]
    );
}

#[test]
fn an_edited_note_keeps_its_place() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 12:00", write(SECOND, "Brincar no chão"));

    mavie.owner("2026-12-25 11:00", write(FIRST, "Subir a serra sem parar"));

    assert_eq!(
        listed(&mavie.screen("2026-12-25 11:00")),
        ["Brincar no chão", "Subir a serra sem parar"]
    );
}

#[test]
fn line_breaks_and_emoji_stay_but_blank_edges_go() {
    let mut mavie = Mavie::new();
    mavie.owner(
        "2026-12-24 11:00",
        write(
            FIRST,
            "\n  Minha saúde importa 💚\n\nE a de quem me ama.  \n",
        ),
    );

    assert_eq!(
        listed(&mavie.screen("2026-12-24 11:00")),
        ["Minha saúde importa 💚\n\nE a de quem me ama."]
    );
}

#[test]
fn a_blank_note_is_not_kept_and_empties_no_other() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Brincar no chão"));

    mavie.owner("2026-12-24 11:01", write(FIRST, " \n"));
    mavie.owner("2026-12-24 11:01", write(SECOND, ""));

    let screen = mavie.screen("2026-12-24 11:01");
    assert_eq!(listed(&screen), ["Brincar no chão"]);
    assert_eq!(screen.fuel_refusal(&note(SECOND, " \n")), Some(Blank));
}

#[test]
fn a_long_note_is_kept_whole_and_one_that_is_too_long_is_refused_whole() {
    let mut mavie = Mavie::new();
    let long = "Quero ter fôlego. ".repeat(200);
    let too_long = "Quero ter fôlego. ".repeat(400);
    mavie.owner("2026-12-24 11:00", write(FIRST, &long));

    mavie.owner("2026-12-24 11:01", write(FIRST, &too_long));

    let screen = mavie.screen("2026-12-24 11:01");
    assert_eq!(listed(&screen), [long.trim()]);
    assert_eq!(screen.fuel_refusal(&note(FIRST, &long)), None);
    assert_eq!(screen.fuel_refusal(&note(FIRST, &too_long)), Some(TooLong));
}

#[test]
fn when_there_is_no_room_left_notes_can_still_be_edited() {
    let mut mavie = Mavie::new();
    for id in 1..=101 {
        mavie.owner("2026-12-24 11:00", write(FuelId(id), "Brincar no chão"));
    }

    mavie.owner("2026-12-24 11:01", write(FIRST, "Subir a serra"));

    let screen = mavie.screen("2026-12-24 11:01");
    let notes = listed(&screen);
    assert_eq!((notes.len(), notes[99]), (100, "Subir a serra"));
    assert_eq!(
        screen.fuel_refusal(&note(FuelId(101), "Mais uma")),
        Some(Full)
    );
    assert_eq!(screen.fuel_refusal(&note(FIRST, "Mais uma")), None);
}

#[test]
fn a_deleted_note_can_be_brought_back_to_its_place() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 12:00", write(SECOND, "Brincar no chão"));

    mavie.owner("2026-12-25 11:00", DeleteFuel(FIRST));
    assert_eq!(
        listed(&mavie.screen("2026-12-25 11:00")),
        ["Brincar no chão", "[deleted]"]
    );

    mavie.owner("2026-12-25 11:01", RestoreFuel(FIRST));
    assert_eq!(
        listed(&mavie.screen("2026-12-25 11:01")),
        ["Brincar no chão", "Subir a serra"]
    );
}

#[test]
fn deleting_or_bringing_back_twice_changes_nothing_more() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));

    mavie.owner("2026-12-24 11:01", DeleteFuel(FIRST));
    mavie.owner("2026-12-24 11:02", DeleteFuel(FIRST));
    assert_eq!(listed(&mavie.screen("2026-12-24 11:02")), ["[deleted]"]);

    mavie.owner("2026-12-24 11:03", RestoreFuel(FIRST));
    mavie.owner("2026-12-24 11:04", RestoreFuel(FIRST));
    assert_eq!(listed(&mavie.screen("2026-12-24 11:04")), ["Subir a serra"]);
}

#[test]
fn only_the_note_deleted_last_can_be_brought_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 12:00", write(SECOND, "Brincar no chão"));

    mavie.owner("2026-12-24 13:00", DeleteFuel(FIRST));
    mavie.owner("2026-12-24 13:01", DeleteFuel(SECOND));
    // The request to delete the first one arrives once more.
    mavie.owner("2026-12-24 13:02", DeleteFuel(FIRST));

    assert_eq!(listed(&mavie.screen("2026-12-24 13:02")), ["[deleted]"]);
    mavie.owner("2026-12-24 13:03", RestoreFuel(FIRST));
    mavie.owner("2026-12-24 13:03", RestoreFuel(SECOND));
    assert_eq!(
        listed(&mavie.screen("2026-12-24 13:03")),
        ["Brincar no chão"]
    );
}

#[test]
fn a_deleted_note_is_gone_for_good_when_the_day_ends() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 23:00", DeleteFuel(FIRST));
    let that_day = mavie.screen("2026-12-25 03:59");
    assert_eq!(listed(&that_day), ["[deleted]"]);
    assert!(that_day.lists_fuel(FIRST));

    let next_day = mavie.screen("2026-12-25 04:00");
    assert_eq!(listed(&next_day), [""; 0]);
    assert!(!next_day.lists_fuel(FIRST));
    mavie.owner("2026-12-25 04:00", RestoreFuel(FIRST));

    assert_eq!(listed(&mavie.screen("2026-12-25 04:00")), [""; 0]);
}

#[test]
fn writing_a_note_that_was_deleted_meanwhile_keeps_the_new_words() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 11:01", DeleteFuel(FIRST));

    // It was still open for editing on another device.
    mavie.owner("2026-12-24 11:02", write(FIRST, "Subir a serra sem parar"));

    assert_eq!(
        listed(&mavie.screen("2026-12-24 11:02")),
        ["Subir a serra sem parar"]
    );
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_change_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");
    let first = write(FIRST, " Subir a serra\n");
    let edited = write(FIRST, "Subir a serra sem parar");
    assert!(mavie.screen("2026-12-24 11:00").lacks(&first, &tapped));

    mavie.owner("2026-12-24 11:00", first.clone());
    let written = mavie.screen("2026-12-24 11:01");
    assert!(!written.lacks(&first, &tapped));
    assert!(written.lacks(&edited, &tapped));
    assert!(written.lacks(&DeleteFuel(FIRST), &tapped));

    mavie.owner("2026-12-24 11:02", DeleteFuel(FIRST));
    let deleted = mavie.screen("2026-12-24 11:03");
    assert!(!deleted.lacks(&DeleteFuel(FIRST), &tapped));
    assert!(deleted.lacks(&RestoreFuel(FIRST), &tapped));

    mavie.owner("2026-12-24 11:04", RestoreFuel(FIRST));
    let restored = mavie.screen("2026-12-24 11:05");
    assert!(!restored.lacks(&RestoreFuel(FIRST), &tapped));
}

#[test]
fn a_note_that_got_lost_as_the_day_ended_is_still_missed() {
    let mavie = Mavie::new();
    let tapped = mavie.now("2026-12-25 03:59");

    let next_day = mavie.screen("2026-12-25 04:00");

    assert!(next_day.lacks(&write(FIRST, "Subir a serra"), &tapped));
}

#[test]
fn the_first_note_is_asked_for_only_while_there_is_none() {
    let mut mavie = Mavie::new();
    assert!(mavie.screen("2026-12-24 11:00").asks_for_first_fuel());

    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    assert!(!mavie.screen("2026-12-24 11:00").asks_for_first_fuel());

    // Right after deleting, bringing it back is what counts.
    mavie.owner("2026-12-24 11:01", DeleteFuel(FIRST));
    assert!(!mavie.screen("2026-12-24 11:01").asks_for_first_fuel());
    assert!(mavie.screen("2026-12-25 11:00").asks_for_first_fuel());
}

#[test]
fn a_test_week_from_before_there_were_notes_goes_on_next_to_them() {
    // Stored by the version before this one, with a week running.
    let mut mavie = Mavie::stored(
        r#"{"check_ins":[{"habit":"movement","day":"2026-12-24"}],"test_weeks":{"running":{"started":"2026-12-24T20:13:18.318Z","ends":"2026-12-31T20:13:18.318Z","next_push":"2026-12-24T20:28:00Z"},"pushes":[]},"phone":null}"#,
    );

    let outcome = mavie.owner("2026-12-24 17:20", write(FIRST, "Subir a serra"));

    assert_eq!(outcome.pushes, []);
    let next_push = mavie.now("2026-12-24 17:28").timestamp();
    assert_eq!(outcome.next_wake, Some(next_push));
    assert_eq!(
        mavie
            .event("2026-12-24 17:28", Event::AlarmFired)
            .pushes
            .len(),
        1
    );
    let screen = mavie.screen("2026-12-24 17:29");
    assert!(screen.checked_in && screen.test_week_ends.is_some());
    assert_eq!(listed(&screen), ["Subir a serra"]);
}

#[test]
fn a_note_marked_as_strong_stays_strong_in_its_place_until_unmarked() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 12:00", write(SECOND, "Brincar no chão"));
    assert_eq!(strong(&mavie.screen("2026-12-24 12:00")), [""; 0]);

    mavie.owner("2026-12-24 12:01", mark(FIRST, true));
    let marked = mavie.screen("2027-03-01 11:00");
    assert_eq!(strong(&marked), ["Subir a serra"]);
    assert_eq!(listed(&marked), ["Brincar no chão", "Subir a serra"]);

    mavie.owner("2027-03-01 11:00", mark(FIRST, false));
    let unmarked = mavie.screen("2027-03-01 11:00");
    assert_eq!(strong(&unmarked), [""; 0]);
    assert_eq!(listed(&unmarked), ["Brincar no chão", "Subir a serra"]);
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_mark_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-25 03:59");
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    // Notes belong to no day, so the next day's screen tells as well.
    let before = mavie.screen("2026-12-25 04:00");
    assert!(before.lacks(&mark(FIRST, true), &tapped));
    assert!(!before.lacks(&mark(FIRST, false), &tapped));

    mavie.owner("2026-12-25 04:01", mark(FIRST, true));

    let after = mavie.screen("2026-12-25 04:01");
    assert!(!after.lacks(&mark(FIRST, true), &tapped));
    assert!(after.lacks(&mark(FIRST, false), &tapped));
}

#[test]
fn a_strong_note_stays_strong_when_edited_or_brought_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 11:01", mark(FIRST, true));

    mavie.owner("2026-12-24 11:02", write(FIRST, "Subir a serra sem parar"));
    assert_eq!(
        strong(&mavie.screen("2026-12-24 11:02")),
        ["Subir a serra sem parar"]
    );

    mavie.owner("2026-12-24 11:03", DeleteFuel(FIRST));
    mavie.owner("2026-12-24 11:04", RestoreFuel(FIRST));
    assert_eq!(
        strong(&mavie.screen("2026-12-24 11:04")),
        ["Subir a serra sem parar"]
    );
}

#[test]
fn marking_twice_or_marking_a_note_that_is_gone_changes_nothing_more() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));

    mavie.owner("2026-12-24 11:01", mark(FIRST, true));
    mavie.owner("2026-12-24 11:01", mark(FIRST, true));
    mavie.owner("2026-12-24 11:01", mark(SECOND, true));
    let marked = mavie.screen("2026-12-24 11:01");
    assert_eq!(strong(&marked), ["Subir a serra"]);
    assert_eq!(listed(&marked), ["Subir a serra"]);

    mavie.owner("2026-12-24 11:02", mark(FIRST, false));
    mavie.owner("2026-12-24 11:02", mark(FIRST, false));
    assert_eq!(strong(&mavie.screen("2026-12-24 11:02")), [""; 0]);
}

#[test]
fn notes_from_before_they_could_be_strong_are_ordinary_and_can_be_marked() {
    // Stored by the version before this one.
    let mut mavie = Mavie::stored(
        r#"{"check_ins":[],"test_weeks":{"running":null,"pushes":[]},"fuel":[{"id":1,"text":"Subir a serra","deleted_on":null},{"id":2,"text":"Brincar no chão","deleted_on":"2026-12-24"}],"phone":null}"#,
    );
    let before = mavie.screen("2026-12-24 11:00");
    assert_eq!(listed(&before), ["[deleted]", "Subir a serra"]);
    assert_eq!(strong(&before), [""; 0]);

    mavie.owner("2026-12-24 11:00", mark(FIRST, true));

    assert_eq!(strong(&mavie.screen("2026-12-24 11:00")), ["Subir a serra"]);
}
