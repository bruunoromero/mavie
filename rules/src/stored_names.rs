//! Reads what was stored before Milestones 11, 12 and 13, under the names that things have now.
//!
//! It can go once Milestone 13 was online for two weeks, and no sooner. What is stored only gets
//! the new names when an event stores it, and loading a screen is none. In an Absence, the only
//! event may be the push of the Weekly Message.
//!
//! With it go the line about it in `skip.rs`, `remote` at [`State`], `serde_json` among the
//! dependencies of this crate, `rules/tests/stored_before.rs` with its folder and
//! the files `stored_before_12.json` and `stored_before_13.json`, and what
//! `rules/examples/simulate.rs` marks as "before Milestone 11", "12" or "13".

use crate::State;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use serde_json::{Map, Value, json};

/// Wherever they are. All else that is gone is skipped by itself.
const RENAMED: [(&str, &str); 5] = [
    ("meeting", "later"),
    ("after_early_meeting", "after_early_later"),
    ("nudge_after_meeting", "nudge_after_later"),
    ("shared_below_note", "shared_above_note"),
    // Of Milestone 12.
    ("rested", "passed_over"),
];

impl<'de> Deserialize<'de> for State {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut stored = Value::deserialize(deserializer)?;
        rename(&mut stored);
        if let Some(state) = stored.as_object_mut() {
            move_changed(state);
        }
        Self::deserialize(stored).map_err(D::Error::custom)
    }
}

impl Serialize for State {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

fn rename(stored: &mut Value) {
    match stored {
        Value::Object(fields) => {
            for (before, now) in RENAMED {
                if let Some(value) = fields.remove(before) {
                    fields.insert(now.to_owned(), value);
                }
            }
            fields.values_mut().for_each(rename);
        }
        Value::Array(items) => items.iter_mut().for_each(rename),
        _ => {}
    }
}

fn move_changed(state: &mut Map<String, Value>) {
    // The last of them had a field of its own.
    if let Some(day) = state.remove("resting").filter(Value::is_string) {
        let passed_over = state.entry("passed_over").or_insert_with(|| json!([]));
        passed_over
            .as_array_mut()
            .into_iter()
            .for_each(|it| it.push(day.clone()));
    }
    // Before Milestone 13 the owner could set off, and a Tiny Version was one way to do that.
    // Before Milestone 11 there were several.
    if let Some(set_off) = state.remove("set_off")
        && (set_off["is_tiny"] == true || set_off["tiny"].is_string())
    {
        state.insert("tiny".to_owned(), set_off);
    }
    // Whose turn it was among the wordings of a push that is gone.
    let own = state.get_mut("wordings").and_then(|it| it.get_mut("own"));
    if let Some(own) = own.and_then(Value::as_object_mut) {
        own.remove("nudge_on_the_way");
    }
    // Mavie proposed more than this.
    let is_gone = |proposed: &Value| proposed["proposal"] != "two_days";
    if state.get("proposed").is_some_and(is_gone) {
        state.remove("proposed");
    }
}
