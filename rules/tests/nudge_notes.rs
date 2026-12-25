//! Some Nudges say why the owner is doing this, in their own words.

mod common;

use common::{Mavie, pick, with_notes, write_fuel};
use mavie_rules::{
    Action::{self, DeleteFuel, RestoreFuel, Set, SetOff},
    Event::AlarmFired,
    FuelId,
    Message::{self, NudgeAfter, NudgeBefore, NudgeFirst, NudgeLast, NudgeOnTheWay},
    MovementSlot::{AfterWork, Lunch},
    Setting,
};

/// Mavie with these notes since the morning of 2026-12-24, and lunch picked on the 25th. The
/// first note has the id 1.
fn lunch_with_notes(texts: &[&str]) -> Mavie {
    let mut mavie = with_notes(texts, &[]);
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie
}

/// What a nudge that is due at that time says, and the note it carries.
fn nudge(mavie: &mut Mavie, local_time: &str) -> (Message, Option<String>) {
    let mut pushes = mavie.event(local_time, AlarmFired).pushes;
    assert_eq!(pushes.len(), 1, "at {local_time}");
    let push = pushes.remove(0);
    (push.message, push.note)
}

#[test]
fn the_one_just_before_the_slot_and_the_last_carry_a_note() {
    let mut mavie = lunch_with_notes(&["Subir a serra"]);
    let note = || Some("Subir a serra".to_owned());
    for (at, expected) in [
        ("12:45", (NudgeFirst, None)),
        ("12:55", (NudgeBefore, note())),
        ("13:05", (NudgeAfter, None)),
        ("13:15", (NudgeLast, note())),
    ] {
        assert_eq!(nudge(&mut mavie, &format!("2026-12-25 {at}")), expected);
    }
}

#[test]
fn every_one_that_can_carries_a_note_if_the_owner_wants_that() {
    let mut mavie = lunch_with_notes(&["Subir a serra"]);
    let messages = [NudgeFirst, NudgeBefore, NudgeAfter, NudgeLast];
    let mut with_note = |day: &str, in_every: bool| {
        mavie.owner(
            &format!("{day} 09:00"),
            Set(Setting::NoteInEveryNudge(in_every)),
        );
        mavie.owner(&format!("{day} 09:00"), pick(Lunch));
        let times = ["12:45", "12:55", "13:05", "13:15"];
        let sent = times.map(|at| nudge(&mut mavie, &format!("{day} {at}")));
        assert_eq!(sent.clone().map(|(message, _)| message), messages);
        sent.map(|(_, note)| note.is_some())
    };
    assert_eq!(with_note("2026-12-25", true), [false, true, true, true]);
    assert_eq!(with_note("2026-12-26", false), [false, true, false, true]);
}

#[test]
fn those_with_something_else_to_say_carry_none() {
    // The first of the day comes only 5 minutes before the slot.
    let mut mavie = lunch_with_notes(&["Subir a serra"]);
    mavie.owner("2026-12-26 12:50", pick(Lunch));
    assert_eq!(nudge(&mut mavie, "2026-12-26 12:55"), (NudgeFirst, None));

    // One for another slot comes a quarter of an hour before it.
    mavie.owner("2026-12-26 12:56", pick(AfterWork));
    assert_eq!(nudge(&mut mavie, "2026-12-26 18:45"), (NudgeBefore, None));

    mavie.owner("2026-12-26 18:46", SetOff);
    for at in ["2026-12-26 18:56", "2026-12-26 19:06", "2026-12-26 19:16"] {
        assert_eq!(nudge(&mut mavie, at), (NudgeOnTheWay, None), "at {at}");
    }
}

#[test]
fn without_notes_they_say_what_they_always_say() {
    let mut mavie = lunch_with_notes(&[]);
    for (at, message) in [
        ("12:45", NudgeFirst),
        ("12:55", NudgeBefore),
        ("13:15", NudgeLast),
    ] {
        let sent = nudge(&mut mavie, &format!("2026-12-25 {at}"));
        assert_eq!(sent, (message, None));
    }
}

/// The notes in the nudges of this many Home Days from the 25th on, by their ids.
fn carried(mavie: &mut Mavie, texts: &[&str], days: &[&str]) -> Vec<usize> {
    let mut carried = Vec::new();
    for day in days {
        mavie.owner(&format!("{day} 09:00"), pick(Lunch));
        for at in ["12:45", "12:55", "13:05", "13:15"] {
            let (_, note) = nudge(mavie, &format!("{day} {at}"));
            let place = |note: String| texts.iter().position(|text| *text == note).unwrap();
            carried.extend(note.map(|note| place(note) + 1));
        }
    }
    carried
}

const FOUR: [&str; 4] = ["Subir a serra", "Brincar no chão", "Dormir bem", "Rir alto"];
/// Home Days.
const DAYS: [&str; 6] = [
    "2026-12-25",
    "2026-12-26",
    "2026-12-27",
    "2027-01-01",
    "2027-01-02",
    "2027-01-03",
];

#[test]
fn every_note_comes_once_before_any_comes_again() {
    let mut mavie = lunch_with_notes(&FOUR);

    let carried = carried(&mut mavie, &FOUR, &DAYS);

    assert_eq!(carried.len(), 12);
    for round in carried.chunks(4) {
        let mut round = round.to_vec();
        round.sort_unstable();
        assert_eq!(round, [1, 2, 3, 4], "{carried:?}");
    }
    assert!(
        carried.windows(2).all(|two| two[0] != two[1]),
        "{carried:?}"
    );
}

#[test]
fn the_only_note_comes_each_time() {
    let one = ["Subir a serra"];
    assert_eq!(
        carried(&mut lunch_with_notes(&one), &one, &DAYS[..2]),
        [1; 4]
    );
}

#[test]
fn a_new_note_comes_before_those_that_came_already() {
    let texts = ["Subir a serra", "Brincar no chão", "Dormir bem"];
    let mut mavie = lunch_with_notes(&texts[..2]);
    carried(&mut mavie, &texts, &DAYS[..1]);

    mavie.owner("2026-12-25 20:00", write_fuel(3, texts[2]));

    assert_eq!(carried(&mut mavie, &texts, &DAYS[1..2])[0], 3);
}

fn delete(id: u64) -> Action {
    DeleteFuel(FuelId(id))
}

#[test]
fn a_deleted_note_never_comes_and_one_brought_back_keeps_its_turn() {
    let mut mavie = lunch_with_notes(&FOUR);
    let first = carried(&mut mavie, &FOUR, &DAYS[..1]);
    let (gone, next): (Vec<_>, Vec<_>) = (1..=4).partition(|id| first.contains(id));

    mavie.owner("2026-12-25 20:00", delete(gone[0] as u64));
    mavie.owner("2026-12-25 20:00", delete(next[0] as u64));
    let mut without = mavie.clone();
    let left = carried(&mut without, &FOUR, &DAYS[1..]);
    assert!(
        !left.contains(&gone[0]) && !left.contains(&next[0]),
        "{left:?}"
    );

    mavie.owner("2026-12-25 20:01", RestoreFuel(FuelId(gone[0] as u64)));
    mavie.owner("2026-12-25 20:01", RestoreFuel(FuelId(next[0] as u64)));
    let mut second = carried(&mut mavie, &FOUR, &DAYS[1..2]);
    second.sort_unstable();
    assert_eq!(second, next);
}

/// How the last nudge of the 25th carries a note with this text.
fn as_carried(text: &str) -> String {
    let mut mavie = lunch_with_notes(&[text]);
    nudge(&mut mavie, "2026-12-25 13:15").1.unwrap()
}

#[test]
fn a_note_that_fits_comes_whole_and_on_one_line() {
    let fits = "Quero subir a escada brincando e chegar lá em cima rindo.";
    assert_eq!(as_carried(fits), fits);
    assert_eq!(as_carried("Saúde:\n\n  dormir  bem"), "Saúde: dormir bem");
}

#[test]
fn a_long_note_ends_after_a_whole_word() {
    for (text, expected) in [
        (
            "Quero subir a escada da casa da minha avó brincando com meus sobrinhos, sem parar no meio para descansar, e ainda ter fôlego para rir juntos até o fim do dia, lá em cima.",
            "Quero subir a escada da casa da minha avó brincando com meus sobrinhos, sem parar no meio para descansar, e ainda ter fôlego para rir juntos até o fim do dia…",
        ),
        (
            "Meu coração agradece cada subida, cada caminhada e cada noite bem dormida desde hoje, e o corpo inteiro também: as costas, os joelhos e a cabeça, que dorme bem agora sim.",
            "Meu coração agradece cada subida, cada caminhada e cada noite bem dormida desde hoje, e o corpo inteiro também: as costas, os joelhos e a cabeça, que dorme bem…",
        ),
    ] {
        assert_eq!(as_carried(text), expected);
    }
    // Without a gap to end at.
    assert_eq!(
        as_carried(&"a".repeat(500)),
        format!("{}…", "a".repeat(159))
    );
}

#[test]
fn a_push_with_any_note_stays_within_what_push_services_take() {
    // They take 4096 bytes, and the encryption needs 103 of them.
    for longest in ["👩‍👩‍👧‍👦", "\u{1}", "\"", "\\ "] {
        let mut mavie = lunch_with_notes(&[&longest.repeat(4_000 / longest.len())]);
        let push = mavie.event("2026-12-25 13:15", AlarmFired).pushes.remove(0);
        let note = serde_json::to_vec(&push.note).unwrap().len();
        // A declarative push has the note once more, next to a title and an address.
        let others = 500;
        assert!(serde_json::to_vec(&push).unwrap().len() + note + others <= 4096 - 103);
    }
}

#[test]
fn the_phone_gets_the_note_next_to_a_message_that_can_do_without() {
    let mut mavie = lunch_with_notes(&["Subir a serra"]);

    let pushes = mavie.event("2026-12-25 13:15", AlarmFired).pushes;

    // What frontend/service-worker.js reads.
    assert_eq!(
        serde_json::to_string(&pushes).unwrap(),
        r#"[{"message":"nudge_last","opens":"home","note":"Subir a serra"}]"#
    );
}
