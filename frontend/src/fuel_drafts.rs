//! Notes being written. What the owner types is kept on the phone until the backend has it,
//! so that neither a failed save, an expired session nor a closed app loses it.

use leptos::prelude::*;
use mavie_rules::{Fuel, FuelId, Screen};
use serde::{Deserialize, Serialize};

const STORAGE_KEY: &str = "fuel_drafts";

/// A note as it is being written.
#[derive(Clone, Serialize, Deserialize)]
pub struct Draft {
    pub fuel: Fuel,
    /// The text when it was opened, empty for a new note.
    original: String,
}

impl Draft {
    pub fn is_new(&self) -> bool {
        self.original.is_empty()
    }

    /// Whether anything would be lost without it.
    pub fn is_changed(&self) -> bool {
        self.fuel.text.trim() != self.original.trim()
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    drafts: Vec<Draft>,
    /// The one in the editor.
    open: Option<FuelId>,
}

impl Kept {
    fn open(&self) -> Option<&Draft> {
        self.drafts
            .iter()
            .find(|draft| Some(draft.fuel.id) == self.open)
    }
}

#[derive(Clone, Copy)]
pub struct Drafts(RwSignal<Kept>);

impl Drafts {
    pub fn new() -> Self {
        let stored = storage().and_then(|storage| storage.get_item(STORAGE_KEY).ok()?);
        let kept = stored.and_then(|json| serde_json::from_str(&json).ok());
        Self(RwSignal::new(kept.unwrap_or_default()))
    }

    /// The draft in the editor.
    pub fn open(self) -> Option<Draft> {
        self.0.with(|kept| kept.open().cloned())
    }

    /// Opens a new note, or the one that was left unfinished.
    pub fn write_new(self) {
        self.change(|kept| {
            let unfinished = kept.drafts.iter().find(|draft| draft.is_new());
            let id = unfinished.map_or_else(random_id, |draft| draft.fuel.id);
            if unfinished.is_none() {
                kept.drafts.push(Draft {
                    fuel: Fuel {
                        id,
                        text: String::new(),
                    },
                    original: String::new(),
                });
            }
            kept.open = Some(id);
        });
    }

    /// Opens a saved note, with the changes to it that were left unfinished.
    pub fn edit(self, fuel: &Fuel) {
        self.change(|kept| {
            if !kept.drafts.iter().any(|draft| draft.fuel.id == fuel.id) {
                kept.drafts.push(Draft {
                    fuel: fuel.clone(),
                    original: fuel.text.clone(),
                });
            }
            kept.open = Some(fuel.id);
        });
    }

    pub fn type_text(self, text: String) {
        self.change(|kept| {
            let open = kept.open;
            let mut drafts = kept.drafts.iter_mut();
            if let Some(draft) = drafts.find(|draft| Some(draft.fuel.id) == open) {
                draft.fuel.text = text;
            }
        });
    }

    /// Closes the editor. What is unfinished stays for the next time.
    pub fn close(self) {
        self.change(|kept| {
            kept.open = None;
            kept.drafts.retain(Draft::is_changed);
        });
    }

    /// Closes the editor and throws away what was typed.
    pub fn discard(self) {
        self.change(|kept| {
            let open = kept.open.take();
            kept.drafts.retain(|draft| Some(draft.fuel.id) != open);
        });
    }

    /// Drops every draft that `screen` proves to be saved, and those of notes that are gone.
    /// Returns whether the editor's was saved.
    pub fn settle(self, screen: &Screen) -> bool {
        let is_saved = |draft: &Draft| draft.is_changed() && screen.has_fuel(&draft.fuel);
        let was_saved = self
            .0
            .with_untracked(|kept| kept.open().is_some_and(is_saved));
        self.change(|kept| {
            let open = kept.open;
            kept.drafts.retain(|draft| {
                let is_open = Some(draft.fuel.id) == open;
                !is_saved(draft) && (is_open || draft.is_new() || screen.lists_fuel(draft.fuel.id))
            });
        });
        was_saved
    }

    fn change(self, change: impl FnOnce(&mut Kept)) {
        self.0.update(change);
        let json = self.0.with_untracked(serde_json::to_string);
        // Without storage, the draft still lives as long as the page.
        if let (Some(storage), Ok(json)) = (storage(), json) {
            _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// Up to 53 bits, which is all that [`FuelId`] may have.
fn random_id() -> FuelId {
    FuelId((js_sys::Math::random() * (1_u64 << 53) as f64) as u64)
}
