use leptos::prelude::window;

/// Kept while the app reloads by itself.
const RELOADING: &str = "reloading";

/// What this device keeps for the app. `None` where the browser doesn't allow it.
pub fn storage() -> Option<web_sys::Storage> {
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

/// Leaves nothing of the owner on this device, also not what is kept only until the app is closed.
pub fn clear() {
    for storage in [storage(), until_closed()].into_iter().flatten() {
        _ = storage.clear();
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
