use leptos::prelude::window;

/// Kept while the app reloads by itself.
const RELOADING: &str = "reloading";

/// What this device keeps for the app. `None` where the browser doesn't allow it.
pub fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// Loads the app again without the owner asking for it.
pub fn reload_by_itself() {
    if let Some(storage) = until_closed() {
        _ = storage.set_item(RELOADING, "yes");
    }
    _ = window().location().reload();
}

/// Whether that is why the app started. Call it once, at the start: it forgets it.
pub fn take_reloaded_by_itself() -> bool {
    let Some(storage) = until_closed() else {
        return false;
    };
    let reloaded = matches!(storage.get_item(RELOADING), Ok(Some(_)));
    _ = storage.remove_item(RELOADING);
    reloaded
}

/// Kept only for as long as this window is open.
fn until_closed() -> Option<web_sys::Storage> {
    window().session_storage().ok().flatten()
}
