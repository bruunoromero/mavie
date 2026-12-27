//! Reads what was stored before Milestone 11, under the names that things have now.
//!
//! It can go once that milestone was online for two weeks, and no sooner. What is stored only gets
//! the new names when an event stores it, and loading a screen is none. In an Absence, the only
//! event may be the push of the Weekly Message.
//!
//! With it go `remote` at [`State`], `serde_json` among the dependencies of this crate,
//! `rules/tests/stored_before.rs` with its folder, and what `rules/examples/simulate.rs` marks as
//! "before Milestone 11".

use crate::State;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use serde_json::{Map, Value, json};

/// Wherever they are. All else that is gone is skipped by itself.
const RENAMED: [(&str, &str); 4] = [
    ("meeting", "later"),
    ("after_early_meeting", "after_early_later"),
    ("nudge_after_meeting", "nudge_after_later"),
    ("shared_below_note", "shared_above_note"),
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
    // The last day of Rest had a field of its own.
    if let Some(day) = state.remove("resting").filter(Value::is_string) {
        let rested = state.entry("rested").or_insert_with(|| json!([]));
        rested
            .as_array_mut()
            .into_iter()
            .for_each(|it| it.push(day.clone()));
    }
    // There were several Tiny Versions.
    if let Some(Value::Object(set_off)) = state.get_mut("set_off")
        && let Some(tiny) = set_off.remove("tiny")
    {
        set_off.insert("is_tiny".to_owned(), json!(!tiny.is_null()));
    }
    // Mavie proposed more than this.
    let is_gone = |proposed: &Value| proposed["proposal"] != "two_days";
    if state.get("proposed").is_some_and(is_gone) {
        state.remove("proposed");
    }
}
