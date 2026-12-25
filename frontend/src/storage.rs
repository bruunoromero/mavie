use leptos::prelude::window;

/// Kept while the app reloads by itself.
const RELOADING: &str = "reloading";

/// What this device keeps for the app. `None` where the browser doesn't allow it.
pub fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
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
