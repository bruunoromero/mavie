//! Lets the browser checks in `e2e/` set the time and what is stored.
//!
//! This module only exists in debug builds, which only `wrangler dev` makes, and it is
//! behind the login like the rest. `scripts/build.sh` refuses any other build that
//! contains it.

use jiff::Timestamp;
use mavie_rules::State;
use serde::Deserialize;
use worker::{Date, Request, Result, Storage};

/// Takes a [`Setup`], and answers with the screen that follows from it.
pub const SETUP_PATH: &str = "/api/debug/setup";
/// Answers with the stored [`State`].
pub const STATE_PATH: &str = "/api/debug/state";

/// `scripts/build.sh` searches builds for the first word of this text.
pub const UNREADABLE: &str = "mavie-debug-setup is unreadable";

/// Erases the owner's object. Answered in `backend/src/lib.rs`.
pub const ERASE_PATH: &str = "/api/debug/erase";

/// Each value of this cookie has a list of Invitations of its own, and so a Host and owners of its
/// own, so checks don't meet.
const LIST_COOKIE: &str = "debug-list";
const CLOCK: &str = "debug_clock_ahead_ms";

#[derive(Deserialize)]
pub struct Setup {
    /// The clock goes on from here. Without it, it stays as it is.
    pub now: Option<Timestamp>,
    /// Replaces what is stored. Without it, nothing is replaced.
    pub state: Option<State>,
}

pub fn list_name(req: &Request) -> Result<Option<String>> {
    let cookies = req.headers().get("Cookie")?.unwrap_or_default();
    Ok(cookies
        .split("; ")
        .filter_map(|cookie| cookie.split_once('='))
        .find(|(name, _)| *name == LIST_COOKIE)
        .map(|(_, value)| value.to_owned()))
}

pub async fn set_clock(storage: &Storage, now: Timestamp) -> Result<()> {
    let ahead = now.as_millisecond() - Date::now().as_millis() as i64;
    storage.put(CLOCK, ahead).await
}

/// How far the clock is ahead of the real one.
pub async fn clock_ahead_ms(storage: &Storage) -> Result<i64> {
    Ok(storage.get(CLOCK).await?.unwrap_or_default())
}
