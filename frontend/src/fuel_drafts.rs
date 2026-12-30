//! Notes being written. What the owner types is kept on the phone until the backend has it,
//! so that neither a failed save, an expired session nor a closed app loses it.
//!
//! Each draft has its own key, and is read again whenever it is needed, so that two windows
//! of the app don't undo each other's work.

use crate::storage::storage;
use leptos::prelude::*;
use mavie_rules::{Fuel, FuelDraft, FuelId, Screen};

/// Followed by the id of the note.
const DRAFT_KEY: &str = "fuel_draft_";
/// Holds the id of the note that was last open in an editor.
const OPEN_KEY: &str = "fuel_open";

#[derive(Clone, Copy)]
pub struct Drafts {
    /// The one in this window's editor.
    open: RwSignal<Option<FuelDraft>>,
    /// The last one sent to be saved. The owner may go on typing meanwhile.
    sent: StoredValue<Option<FuelDraft>>,
    /// Goes off each time a new note was saved.
    pub added: Trigger,
    screen: RwSignal<Option<Screen>>,
}

impl Drafts {
    pub fn new(screen: RwSignal<Option<Screen>>) -> Self {
        let open = read(OPEN_KEY).and_then(|id| draft(FuelId(id.parse().ok()?)));
        Self {
            open: RwSignal::new(open),
            sent: StoredValue::new(None),
            added: Trigger::new(),
            screen,
        }
    }

    /// The draft in the editor.
    pub fn open(self) -> Option<FuelDraft> {
        self.open.get()
    }

    /// The changes to a note that were left unfinished.
    pub fn unfinished(self, id: FuelId) -> Option<FuelDraft> {
        draft(id).filter(FuelDraft::is_changed)
    }

    /// Opens a new note, or one that was left unfinished and has no other place.
    pub fn write_new(self) {
        let unfinished = self.screen.with_untracked(|screen| {
            all().into_iter().find(|draft| match screen {
                Some(screen) => screen.continues_as_new(draft),
                None => draft.is_changed(),
            })
        });
        self.start(unfinished.unwrap_or_else(|| FuelDraft::new(FuelId(random_id()))));
    }

    /// Opens a saved note, with the changes to it that were left unfinished.
    pub fn edit(self, fuel: &Fuel) {
        let unfinished = self.unfinished(fuel.id);
        self.start(unfinished.unwrap_or_else(|| FuelDraft::edit(fuel)));
    }

    pub fn type_text(self, text: String) {
        self.open.update(|open| {
            if let Some(draft) = open {
                draft.text = text;
                keep(draft);
            }
        });
    }

    /// Gives what to send to save the draft in the editor, or `None` if nothing changed.
    pub fn send(self) -> Option<FuelDraft> {
        let draft = self.open.get_untracked().filter(FuelDraft::is_changed);
        self.sent.set_value(draft.clone());
        draft
    }

    /// Lets the draft replace what is saved now, whatever that is.
    pub fn overrule(self) {
        let anyway = self.open.get_untracked().and_then(|draft| {
            self.screen.with_untracked(|screen| {
                Some(screen.as_ref()?.overrule_fuel(&draft, FuelId(random_id())))
            })
        });
        if let Some(anyway) = anyway {
            self.discard();
            self.start(anyway);
        }
    }

    /// Closes the editor. What is unfinished stays for the next time.
    pub fn close(self) {
        if let Some(draft) = self.leave().filter(|draft| !draft.is_changed()) {
            forget(&draft);
        }
    }

    /// Closes the editor and throws away what was typed.
    pub fn discard(self) {
        if let Some(draft) = self.leave() {
            forget(&draft);
        }
    }

    /// Drops every draft that a new screen shows not to be needed. Returns whether the
    /// editor's was saved.
    pub fn settle(self) -> bool {
        let open = self.open.get_untracked();
        self.screen.with(|screen| {
            let Some(screen) = screen else {
                return false;
            };
            let open_id = open.as_ref().map(|open| open.id);
            for draft in all() {
                if Some(draft.id) != open_id && !screen.needs_draft(&draft) {
                    forget(&draft);
                }
            }
            let Some(open) = open else {
                return false;
            };
            if open.is_changed() && !screen.needs_draft(&open) {
                self.discard();
                if open.is_new() {
                    self.added.notify();
                }
                return true;
            }
            let was_sent = |sent: &Option<FuelDraft>| {
                sent.as_ref()
                    .is_some_and(|sent| sent.id == open.id && screen.has_fuel(sent))
            };
            if self.sent.with_value(was_sent) {
                // Saved, but the owner has typed more since.
                self.sent.set_value(None);
                self.start(screen.overrule_fuel(&open, open.id));
            }
            false
        })
    }

    fn start(self, draft: FuelDraft) {
        keep(&draft);
        write(OPEN_KEY, &draft.id.0.to_string());
        self.open.set(Some(draft));
    }

    fn leave(self) -> Option<FuelDraft> {
        let left = self.open.get_untracked()?;
        self.open.set(None);
        // Another window may have opened another note since.
        remove(OPEN_KEY, &left.id.0.to_string());
        Some(left)
    }
}

fn key(id: FuelId) -> String {
    format!("{DRAFT_KEY}{}", id.0)
}

fn draft(id: FuelId) -> Option<FuelDraft> {
    serde_json::from_str(&read(&key(id))?).ok()
}

fn all() -> Vec<FuelDraft> {
    let Some(storage) = storage() else {
        return Vec::new();
    };
    let keys = (0..storage.length().unwrap_or(0)).filter_map(|at| storage.key(at).ok()?);
    keys.filter_map(|key| draft(FuelId(key.strip_prefix(DRAFT_KEY)?.parse().ok()?)))
        .collect()
}

fn keep(draft: &FuelDraft) {
    if let Ok(json) = serde_json::to_string(draft) {
        write(&key(draft.id), &json);
    }
}

fn forget(draft: &FuelDraft) {
    if let Ok(json) = serde_json::to_string(draft) {
        remove(&key(draft.id), &json);
    }
}

fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        _ = storage.set_item(key, value);
    }
}

/// Removes a value unless another window has written a different one.
fn remove(key: &str, value: &str) {
    if read(key).as_deref() == Some(value)
        && let Some(storage) = storage()
    {
        _ = storage.remove_item(key);
    }
}

/// Up to 53 bits, which is all that an id may have.
pub fn random_id() -> u64 {
    (js_sys::Math::random() * (1_u64 << 53) as f64) as u64
}
