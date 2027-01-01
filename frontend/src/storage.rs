//! What this phone keeps, and whose it is. Another owner may have signed in since in another
//! window, so each page belongs to one owner for as long as it lives, and reaches only what is
//! theirs.

use leptos::prelude::window;
use std::cell::{Cell, RefCell};

/// Names whose data is kept here, as the backend does (`protect` in backend/src/auth/mod.rs).
const OWNER_MARK: &str = "Owner-Mark";

thread_local! {
    /// Whose page this is: of the owner whose data it found here, or else of the first who gets an
    /// answer. Signals may hold what they typed, so it never changes.
    static OWNER: RefCell<Option<String>> = RefCell::new(kept_mark());
    static IS_LEAVING: Cell<bool> = const { Cell::new(false) };
}

/// Kept while the app reloads by itself.
const RELOADING: &str = "reloading";

/// The mark of the owner whose page this is.
pub fn owner_mark() -> Option<String> {
    OWNER.with_borrow(Option::clone)
}

/// Whether an answer about the owner with this `mark` is for this page. The first one tells whose
/// page it is.
pub fn is_for_owner(mark: &str) -> bool {
    let is_same =
        OWNER.with_borrow_mut(|owner| *owner.get_or_insert_with(|| mark.to_owned()) == mark);
    if is_same
        && kept_mark().is_none()
        && !is_leaving()
        && let Some(storage) = until_erased()
    {
        _ = storage.set_item(OWNER_MARK, mark);
    }
    is_same && !is_of_another()
}

/// Whether what this page holds is over, and may neither be kept nor sent any more.
pub fn is_leaving() -> bool {
    IS_LEAVING.get()
}

/// Ends all that this page keeps and sends, and erases what this phone has of its owner. `false` if
/// it is another owner's by now, which stays.
pub fn leave() -> bool {
    let is_own = !is_of_another();
    IS_LEAVING.set(true);
    let own = until_erased().filter(|_| is_own);
    for storage in [own, until_closed()].into_iter().flatten() {
        _ = storage.clear();
    }
    is_own
}

fn is_of_another() -> bool {
    kept_mark().is_some_and(|kept| Some(kept) != owner_mark())
}

fn kept_mark() -> Option<String> {
    until_erased()?.get_item(OWNER_MARK).ok()?
}

/// What this device keeps of the owner. `None` where the browser doesn't allow it, and once it
/// isn't theirs: what one window still holds must not come back after another has erased it.
fn storage() -> Option<web_sys::Storage> {
    let is_theirs = !is_leaving() && kept_mark() == owner_mark();
    until_erased().filter(|_| is_theirs)
}

/// Whoever's it is.
fn until_erased() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// Of everything that is kept there.
pub fn keys() -> impl Iterator<Item = String> {
    let storage = storage();
    let count = storage.as_ref().and_then(|it| it.length().ok());
    let key = move |at| storage.as_ref()?.key(at).ok()?;
    (0..count.unwrap_or(0)).filter_map(key)
}

pub fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

pub fn write(key: &str, value: &str) {
    if let Some(storage) = storage() {
        _ = storage.set_item(key, value);
    }
}

pub fn remove(key: &str) {
    if let Some(storage) = storage() {
        _ = storage.remove_item(key);
    }
}

/// Removes a value unless another window has written a different one.
pub fn remove_same(key: &str, value: &str) {
    if read(key).as_deref() == Some(value) {
        remove(key);
    }
}

/// What [`RELOADING`] then says if the backend doesn't know yet that the owner opened the app.
const NOT_TOLD: &str = "not_told";

/// Loads the app again without the owner asking for it. `is_told` is whether the backend knows
/// that they opened it.
pub fn reload_by_itself(is_told: bool) {
    if let Some(storage) = until_closed() {
        _ = storage.set_item(RELOADING, if is_told { "told" } else { NOT_TOLD });
    }
    _ = window().location().reload();
}

/// If that is why the app started, whether the backend knew then that the owner had opened it.
/// Call it once, at the start: it forgets it.
pub fn take_reloaded_by_itself() -> Option<bool> {
    let storage = until_closed()?;
    let reloading = storage.get_item(RELOADING).ok().flatten()?;
    _ = storage.remove_item(RELOADING);
    Some(reloading != NOT_TOLD)
}

/// Kept only for as long as this window is open.
fn until_closed() -> Option<web_sys::Storage> {
    window().session_storage().ok().flatten()
}
