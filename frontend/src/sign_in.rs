//! Signing in leaves the app for Google's pages, and each of them is a step in the browser's
//! history. Once the owner is back, the app goes back over all of them to the step they left, so
//! that no swipe leads there.
//!
//! Browsers only tell how many steps there are, also counting those ahead, never which one this
//! is. Adding a step cuts off what is ahead and so makes the count exact. Without that, the app
//! could end up on one of Google's pages.

use crate::api::LOGIN_URL;
use leptos::{
    ev::MouseEvent,
    prelude::*,
    wasm_bindgen::{JsCast, JsValue},
};
use web_sys::{History, NavigationType, PerformanceNavigationTiming};

/// Which step the owner left, counted from 0. Kept until they are signed in.
const LEFT_AT: &str = "signed_out_at";
/// Browsers drop the first steps when there are too many, at the least 50. Counting is over then.
const MOST_STEPS: u32 = 45;

/// Follows the link to the login, and remembers where from.
pub fn leave(tap: MouseEvent) {
    // One is still kept after a login that failed: there is more to go back over.
    if left_at().is_some() {
        return;
    }
    let Ok(history) = window().history() else {
        return;
    };
    let location = window().location();
    let state = history.state().unwrap_or(JsValue::NULL);
    // Without what a failed login added to it.
    let path = location.pathname().unwrap_or_default();
    _ = history.replace_state_with_url(&state, "", Some(&path));
    let Some(added) = add_step(&history, &state, &path) else {
        return;
    };
    if let Some(storage) = storage() {
        _ = storage.set_item(LEFT_AT, &(added - 1).to_string());
    }
    // Takes the place of the added step.
    tap.prevent_default();
    _ = location.replace(LOGIN_URL);
}

/// Goes back over the steps of a login that worked, if this start of the app comes from one.
/// Then another start follows there, and this one has nothing to show. Nothing happens if the
/// browser doesn't do it.
///
/// Call it once, before the app starts.
pub fn go_back() -> bool {
    match how_loaded() {
        // A failed login, or a page that was asked for, has something to show.
        Some(NavigationType::Navigate) if has_plain_address() => {}
        Some(NavigationType::BackForward) => {
            forget();
            return false;
        }
        _ => return false,
    }
    let Some(left_at) = left_at() else {
        return false;
    };
    forget();
    let Ok(history) = window().history() else {
        return false;
    };
    let Some(added) = add_step(&history, &JsValue::NULL, "/") else {
        return false;
    };
    let steps = i64::from(left_at) - i64::from(added);
    // It is this very step, so only the added one goes.
    if steps >= -1 {
        _ = history.back();
        return false;
    }
    history.go_with_delta(steps as i32).is_ok()
}

/// Whoever goes through the steps by themselves may be anywhere by now.
pub fn forget() {
    if let Some(storage) = storage() {
        _ = storage.remove_item(LEFT_AT);
    }
}

fn left_at() -> Option<u32> {
    storage()?.get_item(LEFT_AT).ok()??.parse().ok()
}

/// Gives which one it is, counted from 0.
fn add_step(history: &History, state: &JsValue, path: &str) -> Option<u32> {
    if history.length().ok()? > MOST_STEPS {
        return None;
    }
    history.push_state_with_url(state, "", Some(path)).ok()?;
    history.length().ok()?.checked_sub(1).filter(|at| *at > 0)
}

fn has_plain_address() -> bool {
    window().location().search().is_ok_and(|it| it.is_empty())
}

fn how_loaded() -> Option<NavigationType> {
    let loads = window().performance()?.get_entries_by_type("navigation");
    let load = loads
        .get(0)
        .dyn_into::<PerformanceNavigationTiming>()
        .ok()?;
    Some(load.type_())
}

/// Belongs to this window, as its steps do.
fn storage() -> Option<web_sys::Storage> {
    window().session_storage().ok().flatten()
}
