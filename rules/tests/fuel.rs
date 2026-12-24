//! The owner's notes to themselves about why they are doing this.

mod common;

use common::Mavie;
use mavie_rules::{
    Action::{self, DeleteFuel, MarkFuel, RestoreFuel, WriteFuel},
    Event, Fuel, FuelDraft, FuelEntry, FuelId,
    FuelRefusal::{Blank, Changed, Deleted, Full, TooLong},
    Screen,
};

const FIRST: FuelId = FuelId(1);
const SECOND: FuelId = FuelId(2);

/// A new note with this text.
fn note(id: FuelId, text: &str) -> FuelDraft {
    let mut draft = FuelDraft::new(id);
    draft.text = text.to_owned();
    draft
}

/// The note whose text was `from`, changed to `to`.
fn change(id: FuelId, from: &str, to: &str) -> FuelDraft {
    let text = from.to_owned();
    let mut draft = FuelDraft::edit(&Fuel { id, text });
    draft.text = to.to_owned();
    draft
}

fn write(id: FuelId, text: &str) -> Action {
    WriteFuel(note(id, text))
}

fn edit(id: FuelId, from: &str, to: &str) -> Action {
    WriteFuel(change(id, from, to))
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

    mavie.owner(
        "2026-12-25 11:00",
        edit(FIRST, "Subir a serra", "Subir a serra sem parar"),
    );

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

    mavie.owner("2026-12-24 11:01", edit(FIRST, "Brincar no chão", " \n"));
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

    let whole = long.trim();
    mavie.owner("2026-12-24 11:01", edit(FIRST, whole, &too_long));

    let screen = mavie.screen("2026-12-24 11:01");
    assert_eq!(listed(&screen), [whole]);
    assert_eq!(screen.fuel_refusal(&note(FIRST, &long)), None);
    assert_eq!(
        screen.fuel_refusal(&change(FIRST, whole, &too_long)),
        Some(TooLong)
    );
}

#[test]
fn when_there_is_no_room_left_notes_can_still_be_edited() {
    let mut mavie = Mavie::new();
    for id in 1..=101 {
        mavie.owner("2026-12-24 11:00", write(FuelId(id), "Brincar no chão"));
    }

    mavie.owner(
        "2026-12-24 11:01",
        edit(FIRST, "Brincar no chão", "Subir a serra"),
    );

    let screen = mavie.screen("2026-12-24 11:01");
    let notes = listed(&screen);
    assert_eq!((notes.len(), notes[99]), (100, "Subir a serra"));
    assert_eq!(
        screen.fuel_refusal(&note(FuelId(101), "Mais uma")),
        Some(Full)
    );
    let another_edit = change(FIRST, "Subir a serra", "Mais uma");
    assert_eq!(screen.fuel_refusal(&another_edit), None);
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
fn every_deleted_note_can_be_brought_back_for_at_least_24_hours() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 12:00", write(SECOND, "Brincar no chão"));
    // Three minutes before the owner's day ends.
    mavie.owner("2026-12-25 03:57", DeleteFuel(FIRST));
    mavie.owner("2026-12-25 03:58", DeleteFuel(SECOND));

    let a_day_later = mavie.screen("2026-12-26 03:58");
    assert_eq!(listed(&a_day_later), ["[deleted]", "[deleted]"]);
    mavie.owner("2026-12-26 03:58", RestoreFuel(FIRST));

    assert_eq!(
        listed(&mavie.screen("2026-12-26 03:58")),
        ["[deleted]", "Subir a serra"]
    );
}

#[test]
fn a_deleted_note_can_be_brought_back_for_24_hours_across_time_zones() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 23:00", DeleteFuel(FIRST));

    // 24 hours later.
    mavie.travel_to("Pacific/Auckland");
    mavie.owner("2026-12-26 15:00", RestoreFuel(FIRST));

    assert_eq!(listed(&mavie.screen("2026-12-26 15:00")), ["Subir a serra"]);
}

#[test]
fn bringing_back_a_note_that_is_gone_for_good_is_too_late() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 23:00", DeleteFuel(FIRST));
    let in_time = mavie.screen("2026-12-27 03:59");
    assert_eq!(listed(&in_time), ["[deleted]"]);
    assert!(!in_time.is_too_late(&RestoreFuel(FIRST)));

    mavie.owner("2026-12-27 04:00", RestoreFuel(FIRST));

    let gone = mavie.screen("2026-12-27 04:00");
    assert_eq!(listed(&gone), [""; 0]);
    assert!(gone.is_too_late(&RestoreFuel(FIRST)));
    assert!(!gone.is_too_late(&DeleteFuel(FIRST)));
}

#[test]
fn a_note_that_was_brought_back_was_not_too_late() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 11:01", DeleteFuel(FIRST));
    mavie.owner("2026-12-24 11:02", RestoreFuel(FIRST));

    let screen = mavie.screen("2026-12-24 11:02");

    assert!(!screen.is_too_late(&RestoreFuel(FIRST)));
}

#[test]
fn deleted_notes_only_take_the_room_that_is_left() {
    let mut mavie = Mavie::new();
    for id in 1..=30 {
        mavie.owner("2026-12-24 11:00", write(FuelId(id), "Brincar no chão"));
        mavie.owner("2026-12-24 11:00", DeleteFuel(FuelId(id)));
    }
    for id in 31..=130 {
        mavie.owner("2026-12-25 11:00", write(FuelId(id), "Subir a serra"));
    }

    let screen = mavie.screen("2026-12-25 11:00");

    let notes = listed(&screen);
    assert_eq!(notes.len(), 120);
    assert_eq!(
        notes.iter().filter(|text| **text == "[deleted]").count(),
        20
    );
}

#[test]
fn an_edit_never_replaces_a_newer_text() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    let on_the_phone = change(FIRST, "Subir a serra", "Subir a serra com vento");
    mavie.owner(
        "2026-12-24 11:01",
        edit(FIRST, "Subir a serra", "Subir a serra sem parar"),
    );

    mavie.owner("2026-12-24 11:02", WriteFuel(on_the_phone.clone()));
    // The request that added the note arrives once more.
    mavie.owner("2026-12-24 11:03", write(FIRST, "Subir a serra"));

    let screen = mavie.screen("2026-12-24 11:03");
    assert_eq!(listed(&screen), ["Subir a serra sem parar"]);
    assert_eq!(screen.fuel_refusal(&on_the_phone), Some(Changed));
    assert!(screen.needs_draft(&on_the_phone));

    // The owner knows, and wants theirs.
    let anyway = screen.overrule_fuel(&on_the_phone, SECOND);
    assert_eq!(screen.fuel_refusal(&anyway), None);
    mavie.owner("2026-12-24 11:04", WriteFuel(anyway));
    assert_eq!(
        listed(&mavie.screen("2026-12-24 11:04")),
        ["Subir a serra com vento"]
    );
}

#[test]
fn an_edit_that_arrives_twice_was_saved() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    let edited = change(FIRST, "Subir a serra", "Subir a serra sem parar");

    mavie.owner("2026-12-24 11:01", WriteFuel(edited.clone()));
    mavie.owner("2026-12-24 11:02", WriteFuel(edited.clone()));

    let screen = mavie.screen("2026-12-24 11:02");
    assert_eq!(listed(&screen), ["Subir a serra sem parar"]);
    assert_eq!(screen.fuel_refusal(&edited), None);
    assert!(!screen.needs_draft(&edited));
}

#[test]
fn a_late_request_never_revives_a_deleted_note() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 11:01", DeleteFuel(FIRST));
    let edited = change(FIRST, "Subir a serra", "Subir a serra sem parar");

    mavie.owner("2026-12-24 11:02", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 11:02", WriteFuel(edited.clone()));

    let screen = mavie.screen("2026-12-24 11:02");
    assert_eq!(listed(&screen), ["[deleted]"]);
    assert_eq!(screen.fuel_refusal(&edited), Some(Deleted));

    let much_later = mavie.screen("2027-03-01 11:00");
    assert_eq!(much_later.fuel_refusal(&edited), Some(Deleted));
}

#[test]
fn an_edit_of_a_deleted_note_can_be_saved_as_a_new_one() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    mavie.owner("2026-12-24 11:01", DeleteFuel(FIRST));
    let edited = change(FIRST, "Subir a serra", "Subir a serra sem parar");
    let screen = mavie.screen("2026-12-24 11:02");
    assert!(screen.needs_draft(&edited) && screen.continues_as_new(&edited));

    let anyway = screen.overrule_fuel(&edited, SECOND);
    mavie.owner("2026-12-24 11:02", WriteFuel(anyway));
    mavie.owner("2026-12-24 11:03", RestoreFuel(FIRST));

    assert_eq!(
        listed(&mavie.screen("2026-12-24 11:03")),
        ["Subir a serra sem parar", "Subir a serra"]
    );
}

#[test]
fn an_older_app_that_sends_only_the_new_text_can_still_edit() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));

    let request = r#"{"write_fuel":{"id":1,"text":"Subir a serra sem parar"}}"#;
    mavie.owner("2026-12-24 11:01", serde_json::from_str(request).unwrap());

    assert_eq!(
        listed(&mavie.screen("2026-12-24 11:01")),
        ["Subir a serra sem parar"]
    );
}

#[test]
fn a_draft_is_needed_until_it_is_saved_unless_nothing_was_typed() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    let screen = mavie.screen("2026-12-24 11:00");

    assert!(!screen.needs_draft(&note(FIRST, "Subir a serra ")));
    assert!(!screen.needs_draft(&note(SECOND, " \n")));
    assert!(screen.needs_draft(&note(SECOND, "Brincar")));
    // Blank edges are no change, and an emptied note is not saved like that.
    assert!(!screen.needs_draft(&change(FIRST, "Subir a serra", " Subir a serra\n")));
    assert!(screen.needs_draft(&change(FIRST, "Subir a serra", "")));
}

#[test]
fn an_unfinished_draft_is_found_at_its_note_or_by_writing_a_new_one() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", write(FIRST, "Subir a serra"));
    let screen = mavie.screen("2026-12-24 11:00");

    assert!(!screen.continues_as_new(&change(FIRST, "Subir a serra", "Subir")));
    assert!(screen.continues_as_new(&note(SECOND, "Brincar")));
    assert!(!screen.continues_as_new(&note(SECOND, "")));
}

#[test]
fn the_app_reads_the_screen_of_a_backend_from_before_there_were_notes() {
    let screen: Screen = serde_json::from_str(
        r#"{"day":"2026-12-24","habit":"movement","checked_in":true,"test_week_ends":null,"test_logs":[],"pushes_broken":false}"#,
    )
    .unwrap();

    assert!(screen.checked_in && screen.fuel.is_empty());
}

#[test]
fn the_app_reads_the_notes_of_a_backend_from_before_they_could_be_strong() {
    let screen: Screen = serde_json::from_str(
        r#"{"day":"2026-12-24","habit":"movement","checked_in":true,"test_week_ends":null,"test_logs":[],"pushes_broken":false,"fuel":[{"note":{"id":1,"text":"Subir a serra"}},{"deleted":2}]}"#,
    )
    .unwrap();

    assert_eq!(listed(&screen), ["Subir a serra", "[deleted]"]);
    assert_eq!(strong(&screen), [""; 0]);
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_change_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");
    let first = write(FIRST, " Subir a serra\n");
    let edited = edit(FIRST, "Subir a serra", "Subir a serra sem parar");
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
    assert!(mavie.screen("2026-12-27 11:00").asks_for_first_fuel());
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

    mavie.owner(
        "2026-12-24 11:02",
        edit(FIRST, "Subir a serra", "Subir a serra sem parar"),
    );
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
