use leptos::prelude::window;

/// What this device keeps for the app. `None` where the browser doesn't allow it.
pub fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}
