//! Every behaviour of Mavie, in plain Rust.
//!
//! This library knows nothing about Cloudflare, HTTP, push or screens (ADR-0002).
//! Time and random choices are always passed in, never read here.

use serde::{Deserialize, Serialize};

/// One area of healthy living the app helps with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    Movement,
}

/// What the owner sees. The backend sends it and the frontend renders it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    pub habit: Habit,
}

/// Decides what the screen shows. Read-only.
pub fn screen() -> Screen {
    Screen {
        habit: Habit::Movement,
    }
}
