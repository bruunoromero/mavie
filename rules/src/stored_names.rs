//! Reads what was stored before the owner said on which weekdays they move, and at what time. What
//! they had said about days and times until then is left out, and Mavie asks them once.
//!
//! `docs/stored.md` says when it can go. With it go `remote` at [`State`], `Settings::fit_week` and
//! `rules/tests/stored_before.rs` with its JSON. `serde_json` goes back to the dev-dependencies of
//! this crate.

use crate::State;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use serde_json::{Map, Value, json};

impl<'de> Deserialize<'de> for State {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut stored = Value::deserialize(deserializer)?;
        // Every state that was stored since then has it.
        let is_from_before = stored.get("knows_week").is_none();
        if let Some(state) = stored.as_object_mut().filter(|_| is_from_before) {
            move_changed(state);
        }
        let mut state = Self::deserialize(stored).map_err(D::Error::custom)?;
        if is_from_before {
            state.settings.fit_week();
        }
        Ok(state)
    }
}

impl Serialize for State {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

/// All else that is gone is skipped by itself.
fn move_changed(state: &mut Map<String, Value>) {
    // Whose turn it was among the wordings of the question.
    let own = state.get_mut("wordings").and_then(|it| it.get_mut("own"));
    if let Some(own) = own.and_then(Value::as_object_mut) {
        own.remove("question");
    }
    if let Some(welcome) = state.get_mut("welcome") {
        if welcome.get("over").is_some() {
            *welcome = json!("over");
        } else if welcome.get("at").is_some_and(|step| *step != "about") {
            // Whoever is further on wasn't asked for the days either.
            *welcome = json!({ "at": "movement_days" });
        }
    }
    let is_gone = |it: &Value| it["proposal"] == "two_days";
    if state.get("proposed").is_some_and(is_gone) {
        state.remove("proposed");
    }
}
