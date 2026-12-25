//! The Comeback: after three Home Days without a check-in, Mavie leads with a note of the owner
//! and only offers something tiny.

mod common;

use common::{Mavie, answer, pick, set_day, write_fuel};
use mavie_rules::{
    Action::{
        self, CheckIn, DeleteFuel, EndMeeting, InMeeting, MarkFuel, Rest, SetOff, ShrinkTo,
        TakeBackSkip, UndoCheckIn,
    },
    Answer::Skip,
    DayKind::{Home, Office},
    Event::AlarmFired,
    FuelId,
    Habit::Movement,
    Message,
    MovementSlot::Lunch,
    Page, Screen,
    Situation::{
        self, Comeback, Night, OfficeDay, OnTheWay, Question, Resting, Skipped, Started, Tiny,
    },
    TinyVersion::AtHome,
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
fn days_of_rest_neither_count_nor_end_a_lapse() {
    let mut mavie = new();
    mavie.owner("2026-12-25 09:00", Rest);
    mavie.owner("2026-12-26 09:00", Rest);
    assert_eq!(mavie.situation("2026-12-29 09:00"), Question);

    mavie.owner("2026-12-29 09:00", Rest);
    // Only the 27th and the 1st count until then.
    assert_eq!(mavie.situation("2027-01-02 09:00"), Question);
    assert_eq!(mavie.situation("2027-01-03 09:00"), Comeback);
}

#[test]
fn a_day_on_which_rest_was_taken_back_counts_and_leaves_the_day_before_alone() {
    // Friday stays a day of Rest, whatever ends the one of Saturday.
    for ends in [TakeBackSkip, answer(Skip), SetOff] {
        let mut mavie = new();
        mavie.owner("2026-12-25 09:00", Rest);
        mavie.owner("2026-12-26 09:00", Rest);
        mavie.owner("2026-12-26 09:01", ends.clone());

        assert_eq!(mavie.situation("2026-12-29 09:00"), Question, "{ends:?}");
        assert_eq!(mavie.situation("2027-01-01 09:00"), Comeback, "{ends:?}");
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
fn a_new_version_never_brings_one_by_itself() {
    // What the version before stored, with a check-in long ago.
    let older = r#"{"check_ins":[{"habit":"movement","day":"2026-12-01"}],"resting":"2026-12-25"}"#;
    let mut mavie = Mavie::stored(older);
    assert_eq!(mavie.situation("2026-12-27 09:00"), Question);

    mavie.event("2026-12-26 09:00", AlarmFired);

    // From then on, the 26th, the 27th and the 29th count.
    assert_eq!(mavie.situation("2026-12-29 09:00"), Question);
    assert_eq!(mavie.situation("2027-01-01 09:00"), Comeback);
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

#[test]
fn choosing_a_tiny_version_leads_to_its_step_and_whatever_ends_it_back_here() {
    for (ends, then) in [
        (vec![InMeeting], Situation::InMeeting),
        (vec![InMeeting, EndMeeting], Comeback),
        (vec![answer(Skip)], Skipped),
        (vec![answer(Skip), TakeBackSkip], Comeback),
        (vec![Rest], Resting),
        (vec![Rest, TakeBackSkip], Tiny(AtHome)),
        (vec![set_day("2026-12-29", Office)], OfficeDay),
        (vec![CheckIn(Movement)], Started),
        // As an older app can.
        (vec![pick(Lunch)], Comeback),
        (vec![SetOff], OnTheWay),
    ] {
        let mut mavie = new();
        mavie.owner("2026-12-29 12:30", ShrinkTo(AtHome));
        assert_eq!(mavie.situation("2026-12-29 12:30"), Tiny(AtHome));

        for action in &ends {
            mavie.owner("2026-12-29 12:31", action.clone());
        }

        assert_eq!(mavie.situation("2026-12-29 12:31"), then, "after {ends:?}");
    }
}

#[test]
fn a_meeting_that_runs_out_leads_back_to_it_also_in_the_evening() {
    let mut mavie = new();
    mavie.owner("2026-12-29 19:40", InMeeting);

    assert_eq!(mavie.situation("2026-12-29 20:09"), Situation::InMeeting);
    assert_eq!(mavie.situation("2026-12-29 20:10"), Comeback);
}

#[test]
fn it_offers_no_slot_not_even_from_a_tiny_version() {
    let mut mavie = new();
    let now = mavie.now("2026-12-29 09:00");
    assert!(!mavie.screen("2026-12-29 09:00").can_change_slot(&now));
    assert!(!mavie.screen("2026-12-29 09:00").says_good_morning(&now));

    mavie.owner("2026-12-29 09:00", ShrinkTo(AtHome));

    let screen = mavie.screen("2026-12-29 09:00");
    assert!(screen.situation(&now).is_launch_sequence());
    assert!(!screen.can_change_slot(&now));
}

#[test]
fn an_app_with_an_older_backend_goes_on_as_on_any_day() {
    let mavie = new();
    let mut older = serde_json::to_value(mavie.screen("2026-12-29 09:00")).unwrap();
    older.as_object_mut().unwrap().remove("comeback").unwrap();

    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.situation(&mavie.now("2026-12-29 09:00")), Question);
}

/// These notes, of which the ids in `strong` are strong. The first note has the id 1.
fn with_notes(texts: &[&str], strong: &[u64]) -> Mavie {
    let mut mavie = new();
    for (id, text) in (1..).zip(texts) {
        mavie.owner("2026-12-24 21:00", write_fuel(id, text));
    }
    for id in strong {
        mavie.owner("2026-12-24 21:01", mark(*id));
    }
    mavie
}

fn mark(id: u64) -> Action {
    let id = FuelId(id);
    MarkFuel { id, strong: true }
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
    assert_eq!(note(&with_notes(&[], &[]), "2026-12-29 09:00"), None);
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

    mavie.owner("2026-12-29 09:00", mark(2));
    assert_eq!(note(&mavie, "2026-12-29 09:01").as_deref(), Some("Serra"));

    // If it is deleted, another one takes its place, and stays too.
    mavie.owner("2026-12-29 09:02", DeleteFuel(FuelId(1)));
    assert_eq!(note(&mavie, "2026-12-29 09:02").as_deref(), Some("Praia"));
    mavie.owner("2026-12-29 09:03", write_fuel(3, "Rir alto"));
    mavie.owner("2026-12-29 09:03", mark(3));
    assert_eq!(note(&mavie, "2026-12-29 09:04").as_deref(), Some("Praia"));

    // The first note ever comes at once.
    let mut mavie = with_notes(&[], &[]);
    mavie.owner("2026-12-29 09:00", write_fuel(1, "Serra"));
    assert_eq!(note(&mavie, "2026-12-29 09:00").as_deref(), Some("Serra"));
}

/// What goes out on that day until midnight if the owner does nothing: when, the message and
/// the note.
fn pushes_of(mavie: &mut Mavie, day: &str) -> Vec<(String, Message, Option<String>)> {
    let before = mavie.event(&format!("{day} 09:00"), AlarmFired);
    let sent = mavie.alarms_until(&format!("{day} 23:59"), before.next_wake);
    let sent = sent.into_iter().map(|(at, push)| {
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
    assert!(carried.chars().count() <= 80 && carried.ends_with('…'));
    assert_eq!(note(&mavie, "2026-12-29 09:00").unwrap(), long.trim());
}

#[test]
fn whoever_responds_gets_no_more_and_the_next_day_after_a_check_in_is_like_any() {
    for action in [CheckIn(Movement), answer(Skip), Rest] {
        let mut mavie = new();
        mavie.owner("2026-12-29 08:00", action);
        assert_eq!(pushes_of(&mut mavie, "2026-12-29"), []);
    }
    let mut mavie = new();
    mavie.owner("2026-12-29 09:00", ShrinkTo(AtHome));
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

#[test]
fn nudges_after_a_choice_ask_about_starting_and_after_a_meeting_offer_little() {
    let mut mavie = new();
    let chosen = mavie.owner("2026-12-29 18:50", ShrinkTo(AtHome));
    let nudges = mavie.clone().nudges_of("2026-12-29", chosen);
    assert_eq!(nudges.len(), 3);
    assert!(nudges.iter().all(|it| it.1 == Message::NudgeTinyVersion));

    let told = mavie.owner("2026-12-29 18:51", InMeeting);
    let nudges = mavie.nudges_of("2026-12-29", told);
    assert_eq!(nudges[0], ("19:21".to_owned(), Message::NudgeComeback));
    assert!(nudges.iter().all(|it| it.1 == Message::NudgeComeback));
}
