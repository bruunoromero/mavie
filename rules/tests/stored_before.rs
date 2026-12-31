//! What was stored before Milestones 11 and 12 loads with everything the owner still has. It goes
//! together with `rules/src/stored_names.rs`.
//!
//! Each file in `stored_before/` is a made-up owner who lived about three months with the version
//! before Milestone 11. It has what that version stored, the screen it showed then, and the
//! pushes it sent in the days after. `stored_before_12.json` is what the version before
//! Milestone 12 stored for an owner who tapped "Não estou bem" on two Home Days and today.
//! `stored_before_13.json` is what the version before Milestone 13 stored for an owner who set off
//! at 18:46 on a Sunday, and again after they chose something smaller at 18:58.

use crate::common;

use common::{Mavie, SAO_PAULO};
use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use mavie_rules::{
    Action, Event,
    Message::{NudgeAfter, NudgeBefore, NudgeLast},
    MovementSlot::AfterWork,
    Situation::{self, GetUp},
};
use serde_json::{Value, json};
use std::{fs, path::Path};

/// What has another name now, or is gone. All else must stay as it was stored.
const CHANGED: [&str; 12] = [
    "anime",
    "boredom",
    "meeting",
    "nudges",
    "proposed",
    "rested",
    "resting",
    "set_aside",
    "set_off",
    "test_weeks",
    "themes",
    "wordings",
];

/// The settings without the places that the owner ticked. A Routine has its own now.
fn without_places(settings: &Value) -> Value {
    let mut settings = settings.clone();
    settings.as_object_mut().unwrap().remove("movement_places");
    settings
}

struct Owner {
    name: String,
    at: String,
    wake: Option<Timestamp>,
    stored: Value,
    screen: Value,
    pushes: Vec<Value>,
}

impl Owner {
    /// Whether they were on their way that day, also with something smaller, which is gone. They
    /// are asked and called as whoever hasn't set off.
    fn had_set_off(&self) -> bool {
        self.stored["set_off"]["day"] == self.screen["day"]
    }

    fn mavie(&self) -> Mavie {
        Mavie::stored(&self.stored.to_string())
    }

    /// What is stored once the first event was handled, which is what every alarm does.
    fn stored_now(&self) -> Value {
        let outcome = self.mavie().event(&self.at, Event::AppOpened);
        serde_json::to_value(outcome.state).unwrap()
    }
}

fn owners() -> Vec<Owner> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stored_before");
    let owner = |file: std::io::Result<fs::DirEntry>| {
        let path = file.unwrap().path();
        let mut it: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        Owner {
            name: path.display().to_string(),
            at: it["at"].as_str().unwrap().to_owned(),
            wake: serde_json::from_value(it["wake"].take()).unwrap(),
            stored: it["stored"].take(),
            screen: it["screen"].take(),
            pushes: serde_json::from_value(it["pushes"].take()).unwrap(),
        }
    };
    let owners: Vec<_> = fs::read_dir(folder).unwrap().map(owner).collect();
    assert!(!owners.is_empty());
    owners
}

#[test]
fn together_they_have_everything_that_is_gone() {
    let all: String = owners().iter().map(|it| it.stored.to_string()).collect();
    for gone in [
        r#""meeting":{"#,
        r#""after_early_meeting":"#,
        r#""nudge_after_meeting":"#,
        r#""shared_below_note":"#,
        r#""tiny":"treadmill_episode""#,
        r#""tiny":"at_home""#,
        r#""tiny":"walk_outside""#,
        r#""tiny":"at_gym""#,
        r#""resting":"2"#,
        r#""anime":{"#,
        r#""accepted":["#,
        r#""proposal":{"theme":"#,
        r#""proposal":"boredom_question""#,
        r#""running":{"#,
    ] {
        assert!(all.contains(gone), "{gone}");
    }
}

#[test]
fn everything_the_owner_still_has_stays_as_it_was() {
    for owner in owners() {
        let now = owner.stored_now();
        for (name, before) in owner.stored.as_object().unwrap() {
            // Opening the app counts as a use.
            let is_asked_again = name == "morning_push" && owner.had_set_off();
            if CHANGED.contains(&name.as_str()) || name == "last_used" || is_asked_again {
                continue;
            }
            let mut expected = before.clone();
            if name == "fuel" {
                for note in expected.as_array_mut().unwrap() {
                    note.as_object_mut().unwrap().remove("strong");
                }
            }
            if name == "settings" {
                expected = without_places(before);
            }
            assert_eq!(now[name], expected, "{name} of {}", owner.name);
        }
    }
}

#[test]
fn what_has_another_name_keeps_what_it_says() {
    for owner in owners() {
        let (before, now, name) = (&owner.stored, owner.stored_now(), &owner.name);
        // The only names in there that changed.
        let renamed = |it: &Value| -> Value {
            let it = it.to_string().replace(r#""meeting":"#, r#""later":"#);
            let it = it.replace("after_early_meeting", "after_early_later");
            let it = it.replace("nudge_after_meeting", "nudge_after_later");
            let it = it.replace("shared_below_note", "shared_above_note");
            serde_json::from_str(&it).unwrap()
        };
        assert_eq!(now["later"], renamed(&before["meeting"]), "{name}");
        assert_eq!(now["nudges"], renamed(&before["nudges"]), "{name}");
        assert_eq!(now["set_aside"], renamed(&before["set_aside"]), "{name}");
        let mut wordings = renamed(&before["wordings"]);
        let own = wordings["own"].as_object_mut().unwrap();
        own.remove("nudge_on_the_way");
        own.remove("nudge_tiny_version");
        assert_eq!(now["wordings"], wordings, "{name}");

        let days = |it: &Value| it.as_array().unwrap().clone();
        let mut passed_over = days(&before["rested"]);
        passed_over.extend(
            before["resting"]
                .is_string()
                .then(|| before["resting"].clone()),
        );
        passed_over.sort_by_key(Value::to_string);
        passed_over.dedup();
        assert_eq!(days(&now["passed_over"]), passed_over, "{name}");
    }
}

#[test]
fn everyone_gets_the_first_tiny_routine() {
    let new = Mavie::new().screen("2026-12-25 11:00").routines;
    assert_eq!(new.len(), 1);
    for owner in owners() {
        assert_eq!(owner.mavie().screen(&owner.at).routines, new);
    }
}

/// Live notes are now listed without deleted entries (which moved to `deleted_fuel`).
fn notes_now(list: &Value) -> Value {
    let entry = |entry: &Value| {
        let it = entry.get("note")?;
        Some(json!({
            "id": it["id"], "text": it["text"],
        }))
    };
    list.as_array().unwrap().iter().filter_map(entry).collect()
}

#[test]
fn they_see_the_same_but_nothing_of_their_test_week() {
    for owner in owners().iter().filter(|it| !it.had_set_off()) {
        let screen = serde_json::to_value(owner.mavie().screen(&owner.at)).unwrap();
        for (field, now) in screen.as_object().unwrap() {
            let before = match field.as_str() {
                "later" => owner.screen["meeting"].clone(),
                "fuel" => notes_now(&owner.screen["fuel"]),
                "settings" => without_places(&owner.screen["settings"]),
                // What the version before didn't know yet has nothing to be compared with.
                field => owner.screen.get(field).unwrap_or(now).clone(),
            };
            assert_eq!(*now, before, "{field} of {}", owner.name);
        }
        for gone in ["test_week_ends", "test_logs"] {
            assert!(screen.get(gone).is_none(), "{gone} of {}", owner.name);
        }
    }
}

#[test]
fn the_same_pushes_come_at_the_same_times_with_the_same_words_but_no_test_push() {
    let zone = TimeZone::get(SAO_PAULO).unwrap();
    for owner in owners().iter().filter(|it| !it.had_set_off()) {
        let mut before = owner.pushes.clone();
        // A test push had a number, before how long each push is worth delivering.
        before.retain_mut(|push| push.as_array_mut().unwrap().remove(4).is_null());
        assert!(!before.is_empty());
        let (mut mavie, mut wake) = (owner.mavie(), owner.wake);
        let mut sent = Vec::new();
        while sent.len() < before.len() {
            let at = wake.unwrap();
            let local: DateTime = at.to_zoned(zone.clone()).datetime();
            let outcome = mavie.event(&local.to_string(), Event::AlarmFired);
            wake = outcome.next_wake;
            sent.extend(outcome.pushes.into_iter().map(|push| {
                let useful_for = push.useful_for.as_secs();
                json!([at, push.message, push.wording, push.note, useful_for])
            }));
        }
        // Which words of a Comeback fit goes by what it suggests now.
        for push in before.iter_mut().chain(&mut sent) {
            if push[1].as_str().unwrap().contains("comeback") {
                push[2].take();
            }
        }
        let before = json!(before).to_string();
        let before = before.replace("nudge_after_meeting", "nudge_after_later");
        assert_eq!(json!(sent).to_string(), before, "{}", owner.name);
    }
}

#[test]
fn what_waits_for_an_answer_still_does() {
    for (proposal, expected) in [
        (json!("two_days"), json!("two_days")),
        (json!("workout_plan"), json!("workout_plan")),
        (json!("boredom_question"), Value::Null),
        (json!({ "theme": "old_favorite" }), Value::Null),
    ] {
        let stored = json!({
            "proposed": { "day": "2026-12-25", "proposal": proposal, "answered": false },
        });
        let screen = Mavie::stored(&stored.to_string()).screen("2026-12-25 09:00");
        assert_eq!(serde_json::to_value(screen).unwrap()["proposal"], expected);
    }
}

const BEFORE_12: &str = include_str!("stored_before_12.json");

#[test]
fn days_of_not_feeling_well_are_passed_over_from_then_on() {
    let mut mavie = Mavie::stored(BEFORE_12);
    // Before and after an event stores them under their new name.
    for _ in 0..2 {
        // Only the 27th and the 1st are quiet Home Days until then.
        assert_eq!(mavie.situation("2027-01-02 09:00"), Situation::Question);
        assert_eq!(mavie.situation("2027-01-03 09:00"), Situation::Comeback);
        for at in ["2026-12-29 10:00", "2026-12-30 09:00"] {
            assert!(!mavie.screen(at).welcomes_back(&mavie.now(at)), "{at}");
        }
        let state = mavie.event("2026-12-29 10:00", Event::AppOpened).state;
        let state = serde_json::to_value(state).unwrap();
        let days = json!(["2026-12-25", "2026-12-26", "2026-12-29"]);
        assert_eq!(state["passed_over"], days);
    }
}

#[test]
fn all_else_beside_them_stays_as_it_was() {
    let mut before: Value = serde_json::from_str(BEFORE_12).unwrap();
    before["settings"] = without_places(&before["settings"]);
    let mut mavie = Mavie::stored(BEFORE_12);
    let now = mavie.event("2026-12-29 10:00", Event::AppOpened).state;
    let now = serde_json::to_value(now).unwrap();
    for (name, before) in before.as_object().unwrap() {
        // The test weeks are gone too. Water and meals are asked about again today, because only
        // Movement was skipped. And Mavie proposes to make a Workout Plan.
        let changed = [
            "rested",
            "test_weeks",
            "water_nudges",
            "meal_push",
            "proposed",
        ];
        if !changed.contains(&name.as_str()) {
            assert_eq!(now[name], *before, "{name}");
        }
    }
}

#[test]
fn such_a_day_is_not_today_until_the_owner_takes_that_back() {
    let mut mavie = Mavie::stored(BEFORE_12);
    let at = "2026-12-29 10:00";
    assert_eq!(mavie.situation(at), Situation::Skipped);

    let state = mavie.owner(at, Action::TakeBackSkip).state;

    let state = serde_json::to_value(state).unwrap();
    assert_eq!(state["passed_over"], json!(["2026-12-25", "2026-12-26"]));
    assert_eq!(mavie.situation(at), Situation::Question);
    assert!(!mavie.screen(at).welcomes_back(&mavie.now(at)));
}

/// Mavie as the version before Milestone 13 stored them, by the name in the file.
fn before_13(name: &str) -> (Value, Mavie) {
    let mut all: Value =
        serde_json::from_str(include_str!("stored_before_13.json")).expect("the stored states");
    let stored = all[name].take();
    let mavie = Mavie::stored(&stored.to_string());
    (stored, mavie)
}

#[test]
fn whoever_had_set_off_is_at_the_first_step_and_is_called_as_there() {
    let (_, mut mavie) = before_13("on_the_way");
    assert_eq!(mavie.situation("2026-12-27 18:50"), GetUp(AfterWork));

    let opened = mavie.event("2026-12-27 18:50", Event::AppOpened);

    assert_eq!(
        mavie.nudges_of("2026-12-27", opened),
        [
            ("18:55".to_owned(), NudgeBefore),
            ("19:05".to_owned(), NudgeAfter),
            ("19:15".to_owned(), NudgeLast),
        ]
    );
}

#[test]
fn whoever_had_chosen_something_smaller_is_there_too() {
    let (_, mut mavie) = before_13("smaller_after_that");
    assert_eq!(mavie.situation("2026-12-27 18:59"), GetUp(AfterWork));

    let opened = mavie.event("2026-12-27 18:59", Event::AppOpened);

    let nudges = [("19:05", NudgeAfter), ("19:15", NudgeLast)];
    let nudges = nudges.map(|(at, message)| (at.to_owned(), message));
    assert_eq!(mavie.nudges_of("2026-12-27", opened), nudges);
}

#[test]
fn all_else_beside_the_way_there_stays_as_it_was() {
    for (name, at) in [
        ("on_the_way", "2026-12-27 18:50"),
        ("smaller_after_that", "2026-12-27 18:59"),
    ] {
        let (mut before, mut mavie) = before_13(name);
        let state = mavie.event(at, Event::AppOpened).state;
        let mut now = serde_json::to_value(state).unwrap();
        before["settings"] = without_places(&before["settings"]);
        // The turn of the pushes that are gone.
        let own = before["wordings"]["own"].as_object_mut().unwrap();
        assert!(own.remove("nudge_on_the_way").is_some());
        assert!(own.remove("nudge_tiny_version").is_some());
        // Those still to come go by the slot again.
        before["nudges"]["planned"].take();
        now["nudges"]["planned"].take();
        for (field, before) in before.as_object().unwrap() {
            if field != "set_off" {
                assert_eq!(now[field], *before, "{field} of {name}");
            }
        }
    }
}
