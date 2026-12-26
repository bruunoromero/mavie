//! Mavie once offered Themes and asked what got boring, and doesn't any more. Stored state still
//! has both in it, and phones can still run an app that answers them.

mod common;

use common::{Mavie, write_fuel};
use mavie_rules::{
    Action::{self, SetOff},
    Event::AppOpened,
    Situation::OnTheWay,
};
use serde_json::{Value, json};

// The 24th of December is a Thursday, and so an Office Day: a calm home all day until 20:00.
const AT: &str = "2026-12-24 09:00";

/// The owner goes by a Theme, and was asked what got boring this morning.
fn who_had_both() -> Mavie {
    let stored = json!({
        "remembers_since": "2026-12-01",
        "last_used": "2026-12-24",
        "themes": {
            "count_from": "2026-12-16",
            "had": ["new_playlist", "character_workout"],
            "last_turn": "2026-12-17",
            "accepted": ["character_workout", "2026-12-17"],
        },
        "boredom": {
            "unanswered": ["2026-12-18", "2026-12-19", "2026-12-20", "2026-12-22"],
            "nudged": { "day": "2026-12-22", "is_settled": false },
            "last_asked": "2026-12-24",
            "is_put_off": false,
        },
        "proposed": { "day": "2026-12-24", "proposal": "boredom_question", "answered": false },
    });
    Mavie::stored(&stored.to_string())
}

/// The owner was offered a Theme this morning, and is due to be asked what got boring.
fn who_was_offered_one() -> Mavie {
    let stored = json!({
        "remembers_since": "2026-12-01",
        "last_used": "2026-12-24",
        "themes": { "count_from": "2026-12-24", "had": ["old_favorite"], "last_turn": "2026-12-24" },
        "boredom": { "unanswered": ["2026-12-18", "2026-12-19", "2026-12-20", "2026-12-22"] },
        "proposed": { "day": "2026-12-24", "proposal": { "theme": "old_favorite" } },
    });
    Mavie::stored(&stored.to_string())
}

/// What an older app sends, by the names it has for them.
fn sent(action: Value) -> Action {
    serde_json::from_value(action).unwrap()
}

fn has_note_in_every_nudge(mavie: &Mavie, at: &str) -> bool {
    mavie.screen(at).settings.note_in_every_nudge
}

fn ask_for_more_notes(more: bool) -> Action {
    sent(json!({ "answer_boredom": { "note_in_every_nudge": more } }))
}

#[test]
fn what_was_stored_is_kept_but_never_shown() {
    for mut mavie in [who_had_both(), who_was_offered_one()] {
        // Another fortnight, and more days without a word than it once took to be asked.
        for day in ["2026-12-24", "2026-12-31", "2027-01-07"] {
            let at = format!("{day} 09:00");
            mavie.event(&at, AppOpened);
            let screen = mavie.screen(&at);
            assert_eq!(screen.proposal(&mavie.now(&at)), None, "{day}");
            let sent = serde_json::to_string(&screen).unwrap();
            for name in ["theme", "character_workout", "old_favorite", "boring"] {
                assert!(!sent.contains(name), "{name} in {sent}");
            }
        }
        let state = serde_json::to_value(mavie.event(AT, AppOpened).state).unwrap();
        assert_eq!(state["boredom"]["unanswered"][3], "2026-12-22");
        assert!(!state["themes"]["had"].as_array().unwrap().is_empty());
    }
    let state = who_had_both().event(AT, AppOpened).state;
    let accepted = &serde_json::to_value(state).unwrap()["themes"]["accepted"];
    assert_eq!(accepted, &json!(["character_workout", "2026-12-17"]));
}

#[test]
fn an_accepted_theme_does_not_go_along_any_more() {
    let (mut had, mut never) = (who_had_both(), Mavie::new());
    let at = "2026-12-25 12:00";
    for mavie in [&mut had, &mut never] {
        mavie.owner(at, SetOff);
        assert_eq!(mavie.situation(at), OnTheWay);
    }
    let company = |mavie: &Mavie| mavie.screen(at).company(&mavie.now(at));
    assert_eq!(company(&had), company(&never));
}

#[test]
fn an_older_app_that_still_answers_gets_the_screen_as_it_was() {
    let themes = [
        "new_playlist",
        "saved_episode",
        "old_favorite",
        "back_and_forth",
        "surprise_machine",
        "walk_with_story",
        "dance_floor",
        "character_workout",
    ];
    let mut answers = Vec::new();
    for theme in themes {
        for action in ["accept_theme", "decline_theme", "end_theme"] {
            answers.push(json!({ action: theme }));
        }
        answers.push(json!({ "answer_boredom": { "theme": theme } }));
    }
    for answer in ["close", "times", "write_note", "anime"] {
        answers.push(json!({ "answer_boredom": answer }));
    }
    for mut mavie in [who_had_both(), who_was_offered_one(), Mavie::new()] {
        mavie.owner(AT, write_fuel(1, "Subir a serra"));
        for answer in &answers {
            let mut mavie = mavie.clone();
            let before = mavie.screen(AT);
            let opened = mavie.clone().event(AT, AppOpened);
            let action = sent(answer.clone());

            let outcome = mavie.owner(AT, action.clone());

            assert_eq!(mavie.screen(AT), before, "{answer}");
            assert_eq!(outcome.pushes, [], "{answer}");
            assert_eq!(outcome.next_wake, opened.next_wake, "{answer}");
            // Nothing tells the owner that it failed.
            assert!(!before.lacks(&action, &mavie.now(AT)), "{answer}");
        }
    }
}

#[test]
fn how_often_notes_come_can_still_be_answered_once_if_an_older_version_asked() {
    let mut mavie = who_had_both();
    mavie.owner(AT, ask_for_more_notes(true));
    assert!(has_note_in_every_nudge(&mavie, AT));
    // The owner changes it in the settings, and the request of before is repeated.
    let off = Action::Set(mavie_rules::Setting::NoteInEveryNudge(false));
    mavie.owner(AT, off);
    mavie.owner(AT, ask_for_more_notes(true));
    assert!(!has_note_in_every_nudge(&mavie, AT));

    // Another answer came first, the day is over, or nobody asked.
    let mut closed = who_had_both();
    closed.owner(AT, sent(json!({ "answer_boredom": "close" })));
    closed.owner(AT, ask_for_more_notes(true));
    assert!(!has_note_in_every_nudge(&closed, AT));
    let late = "2026-12-25 09:00";
    for (mut mavie, at) in [
        (who_had_both(), late),
        (who_was_offered_one(), AT),
        (Mavie::new(), AT),
    ] {
        mavie.owner(at, ask_for_more_notes(true));
        assert!(!has_note_in_every_nudge(&mavie, at));
    }
}

#[test]
fn how_often_notes_come_stays_as_it_was() {
    let stored = json!({
        "settings": { "note_in_every_nudge": true, "slot_times": { "after_work": "18:30" } },
        "proposed": { "day": "2026-12-20", "proposal": "boredom_question", "answered": true },
    });
    let mut mavie = Mavie::stored(&stored.to_string());
    mavie.event(AT, AppOpened);
    let settings = mavie.screen(AT).settings;
    assert!(settings.note_in_every_nudge);
    assert_eq!(
        settings.slot_times.of(mavie_rules::MovementSlot::AfterWork),
        common::clock("18:30")
    );
}
