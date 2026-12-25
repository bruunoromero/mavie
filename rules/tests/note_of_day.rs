//! The home shows one of the owner's notes each day.

mod common;

use common::{Mavie, SAO_PAULO, write_fuel};
use jiff::{ToSpan, civil::date};
use mavie_rules::{
    Action::{self, CheckIn, DeleteFuel, MarkFuel, RestoreFuel, SetOff, WriteFuel},
    Fuel, FuelDraft, FuelEntry, FuelId,
    Habit::Movement,
    Screen,
};

fn write(mavie: &mut Mavie, local_time: &str, id: u64, text: &str) {
    mavie.owner(local_time, write_fuel(id, text));
}

fn mark(id: u64, strong: bool) -> Action {
    MarkFuel {
        id: FuelId(id),
        strong,
    }
}

/// Mavie with these notes since the morning of 2026-12-24. The first has the id 1.
fn with_notes(texts: &[&str]) -> Mavie {
    let mut mavie = Mavie::new();
    for (id, text) in (1..).zip(texts) {
        write(&mut mavie, "2026-12-24 08:00", id, text);
    }
    mavie
}

/// What an app shows in the evening that loaded its screen at that time. Until then, a Comeback
/// could have a note of its own.
fn shown(mavie: &Mavie, local_time: &str) -> Option<String> {
    let screen = mavie.screen(local_time);
    let evening = local_time
        .replace(" 09:00", " 21:00")
        .replace(" 12:00", " 21:00");
    let note = screen.note_of_day(&mavie.now(&evening));
    note.map(str::to_owned)
}

/// The id of the note with this text.
fn id_of(screen: &Screen, text: &str) -> FuelId {
    let mut notes = screen.fuel.iter().filter_map(|entry| match entry {
        FuelEntry::Note { fuel, .. } => Some(fuel),
        FuelEntry::Deleted(_) => None,
    });
    notes.find(|fuel| fuel.text == text).unwrap().id
}

/// Noon on this many days from 2026-12-24 on.
fn days(count: i64) -> impl Iterator<Item = String> {
    (0..count).map(|day| format!("{} 12:00", date(2026, 12, 24) + day.days()))
}

/// Fails if two days running have the same note, or one has none.
fn assert_changes_daily(shown: &[Option<String>]) {
    assert!(shown.iter().all(Option::is_some), "{shown:?}");
    assert!(shown.windows(2).all(|two| two[0] != two[1]), "{shown:?}");
}

const FOUR: [&str; 4] = ["Subir a serra", "Brincar no chão", "Dormir bem", "Rir alto"];

#[test]
fn without_notes_the_space_is_empty() {
    assert_eq!(shown(&Mavie::new(), "2026-12-24 11:00"), None);
}

#[test]
fn the_only_note_is_there_every_day() {
    let mavie = with_notes(&["Subir a serra"]);

    for day in days(5) {
        assert_eq!(shown(&mavie, &day).as_deref(), Some("Subir a serra"));
    }
}

#[test]
fn the_first_step_shows_it_and_the_second_does_not() {
    let mut mavie = with_notes(&["Subir a serra"]);
    assert!(shown(&mavie, "2026-12-25 18:50").is_some());

    mavie.owner("2026-12-25 18:50", SetOff);
    assert_eq!(shown(&mavie, "2026-12-25 18:50"), None);

    mavie.owner("2026-12-25 19:00", CheckIn(Movement));
    assert!(shown(&mavie, "2026-12-25 19:00").is_some());
}

#[test]
fn a_day_keeps_its_note_until_it_ends_and_the_next_one_has_another() {
    let mavie = with_notes(&FOUR);
    let first = shown(&mavie, "2026-12-25 04:00");

    assert!(first.is_some());
    assert_eq!(shown(&mavie, "2026-12-25 15:00"), first);
    assert_eq!(shown(&mavie, "2026-12-26 03:59"), first);
    assert_ne!(shown(&mavie, "2026-12-26 04:00"), first);
}

#[test]
fn every_day_differs_from_the_one_before_whether_or_not_anything_happens() {
    let mut mavie = with_notes(&FOUR);
    let quiet: Vec<_> = days(100).map(|day| shown(&mavie, &day)).collect();
    assert_changes_daily(&quiet);

    let mut busy = Vec::new();
    for (count, day) in days(100).enumerate() {
        if count % 3 == 0 {
            mavie.owner(&day, CheckIn(Movement));
        }
        busy.push(shown(&mavie, &day));
    }
    assert_eq!(busy, quiet);
}

#[test]
fn two_notes_take_turns() {
    let mut mavie = with_notes(&FOUR[..2]);
    mavie.owner("2026-12-24 08:01", mark(1, true));

    let shown: Vec<_> = days(10).map(|day| shown(&mavie, &day)).collect();

    assert_changes_daily(&shown);
}

#[test]
fn strong_notes_come_up_more_often_and_the_others_still_come_up() {
    let mut mavie = with_notes(&FOUR);
    mavie.owner("2026-12-24 08:01", mark(3, true));

    let shown: Vec<_> = days(200).filter_map(|day| shown(&mavie, &day)).collect();
    let count = |text| shown.iter().filter(|shown| *shown == text).count();

    let [first, second, strong, fourth] = FOUR.map(count);
    let most = first.max(second).max(fourth);
    assert!(strong > most * 5 / 4, "{strong} times, others up to {most}");
    assert!(first.min(second).min(fourth) >= 20);
}

#[test]
fn nothing_the_owner_does_to_other_notes_changes_the_note_of_today() {
    // On many days, because one could be lucky.
    for day in days(30) {
        let mut mavie = with_notes(&FOUR);
        let before = shown(&mavie, &day);
        let today = id_of(&mavie.screen(&day), before.as_ref().unwrap());
        let other = FuelId(today.0 % 4 + 1);

        write(&mut mavie, &day, 5, "Dançar");
        mavie.owner(&day, mark(5, true));
        assert_eq!(shown(&mavie, &day), before);
        mavie.owner(&day, mark(today.0, true));
        mavie.owner(&day, mark(today.0, false));
        mavie.owner(&day, DeleteFuel(other));
        assert_eq!(shown(&mavie, &day), before);
        mavie.owner(&day, RestoreFuel(other));
        assert_eq!(shown(&mavie, &day), before);
    }
}

#[test]
fn every_day_differs_from_the_one_before_also_when_notes_come_and_go() {
    let mut mavie = with_notes(&FOUR[..2]);
    let mut yesterday = shown(&mavie, "2026-12-24 12:00");
    for (id, day) in (3..).zip(days(60).skip(1)) {
        assert_ne!(shown(&mavie, &day), yesterday);

        write(&mut mavie, &day, id, &format!("Nota {id}"));
        mavie.owner(&day, mark(id - 1, true));
        // Some days that is the note of the day, and some days the one of yesterday.
        mavie.owner(&day, DeleteFuel(FuelId(id - 2)));

        let today = shown(&mavie, &day);
        assert!(today.is_some());
        assert_ne!(today, yesterday);
        yesterday = today;
    }
}

#[test]
fn an_edited_note_shows_its_new_text() {
    let mut mavie = with_notes(&FOUR);
    let day = "2026-12-27 12:00";
    let text = shown(&mavie, day).unwrap();
    let id = id_of(&mavie.screen(day), &text);

    let mut draft = FuelDraft::edit(&Fuel { id, text });
    draft.text = "Subir a serra sem parar".to_owned();
    mavie.owner(day, WriteFuel(draft));

    assert_eq!(
        shown(&mavie, day).as_deref(),
        Some("Subir a serra sem parar")
    );
}

#[test]
fn a_deleted_note_is_replaced_by_one_that_stays_for_the_day() {
    for (yesterday, day) in days(30).zip(days(31).skip(1)) {
        let mut mavie = with_notes(&FOUR);
        let yesterday = shown(&mavie, &yesterday);
        let text = shown(&mavie, &day).unwrap();
        let id = id_of(&mavie.screen(&day), &text);

        mavie.owner(&day, DeleteFuel(id));
        let replacement = shown(&mavie, &day);
        assert!(replacement.is_some());
        assert_ne!(replacement.as_ref(), Some(&text));
        assert_ne!(replacement, yesterday);

        write(&mut mavie, &day, 5, "Dançar");
        mavie.owner(&day, RestoreFuel(id));
        assert_eq!(shown(&mavie, &day), replacement);
    }
}

#[test]
fn deleting_the_last_note_empties_the_space_until_there_is_one_again() {
    let mut mavie = with_notes(&["Subir a serra"]);

    mavie.owner("2026-12-24 12:00", DeleteFuel(FuelId(1)));
    assert_eq!(shown(&mavie, "2026-12-24 12:00"), None);
    assert_eq!(shown(&mavie, "2026-12-25 12:00"), None);

    mavie.owner("2026-12-25 12:00", RestoreFuel(FuelId(1)));
    assert_eq!(
        shown(&mavie, "2026-12-25 12:00").as_deref(),
        Some("Subir a serra")
    );
}

#[test]
fn a_day_that_comes_again_on_a_trip_has_the_same_note() {
    // On many days, because one could be lucky.
    for day in 1..=28 {
        let mut mavie = with_notes(&FOUR);
        let (evening, night) = (
            format!("2027-01-{day:02} 21:00"),
            format!("2027-01-{day:02} 21:30"),
        );
        let first = shown(&mavie, &evening);

        // The same moment is already the next morning in Tokyo.
        mavie.travel_to("Asia/Tokyo");
        let next_morning = format!("{} 09:00", date(2027, 1, day) + 1.day());
        let second = shown(&mavie, &next_morning);
        assert_ne!(second, first);
        mavie.owner(&next_morning, CheckIn(Movement));
        write(&mut mavie, &next_morning, 5, "Dançar");
        assert_eq!(shown(&mavie, &next_morning), second);

        mavie.travel_to(SAO_PAULO);
        assert_eq!(shown(&mavie, &night), first);
        mavie.owner(&night, CheckIn(Movement));
        assert_eq!(shown(&mavie, &night), first);

        mavie.travel_to("Asia/Tokyo");
        assert_eq!(shown(&mavie, &next_morning), second);
    }
}

#[test]
fn notes_from_before_there_was_a_note_of_the_day_take_turns_right_away() {
    // Stored by the version before this one, and nothing happens after it.
    let mut mavie = Mavie::stored(
        r#"{"check_ins":[{"habit":"movement","day":"2026-12-24"}],"test_weeks":{"running":null,"pushes":[]},"fuel":[{"id":1,"text":"Subir a serra","strong":true,"deleted_on":null},{"id":2,"text":"Brincar no chão","strong":false,"deleted_on":null},{"id":3,"text":"Dormir bem","strong":false,"deleted_on":"2026-12-24"},{"id":4,"text":"Rir alto","strong":false,"deleted_on":null}],"phone":{"subscription":7,"gone":false}}"#,
    );
    let quiet: Vec<_> = days(60).map(|day| shown(&mavie, &day)).collect();
    assert_changes_daily(&quiet);
    assert!(!quiet.contains(&Some("Dormir bem".to_owned())));

    mavie.owner("2026-12-24 12:00", CheckIn(Movement));

    assert_eq!(shown(&mavie, "2026-12-24 12:00"), quiet[0]);
    assert_eq!(shown(&mavie, "2026-12-25 12:00"), quiet[1]);
}

#[test]
fn the_app_reads_the_screen_of_a_backend_from_before_there_was_a_note_of_the_day() {
    let screen: Screen = serde_json::from_str(
        r#"{"day":"2026-12-24","habit":"movement","checked_in":false,"test_week_ends":null,"test_logs":[],"pushes_broken":false,"fuel":[{"note":{"id":1,"text":"Subir a serra","strong":true}}]}"#,
    )
    .unwrap();

    let now = Mavie::new().now("2026-12-24 11:00");
    assert_eq!(screen.note_of_day(&now), None);
}
