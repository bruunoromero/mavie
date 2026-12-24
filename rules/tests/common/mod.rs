//! Lets tests read like days in the owner's life.

// Each test file compiles its own copy and uses only part of it.
#![allow(dead_code)]

use jiff::Zoned;
use mavie_rules::{Action, Event, Outcome, Screen, State, handle, screen};

pub const SAO_PAULO: &str = "America/Sao_Paulo";

/// Mavie as the owner lives with it. Between events the state is stored and read
/// back, as if the backend restarted every time.
pub struct Mavie {
    stored: String,
    time_zone: &'static str,
}

impl Mavie {
    pub fn new() -> Self {
        Self::stored(&serde_json::to_string(&State::default()).unwrap())
    }

    /// Mavie with what an earlier version stored.
    pub fn stored(state: &str) -> Self {
        Self {
            stored: state.to_owned(),
            time_zone: SAO_PAULO,
        }
    }

    pub fn travel_to(&mut self, time_zone: &'static str) {
        self.time_zone = time_zone;
    }

    /// The owner does something at a local time such as `2026-12-24 11:00`.
    pub fn owner(&mut self, local_time: &str, action: Action) -> Outcome {
        self.event(local_time, Event::Owner(action))
    }

    pub fn event(&mut self, local_time: &str, event: Event) -> Outcome {
        let outcome = handle(self.state(), &self.now(local_time), event);
        self.stored = serde_json::to_string(&outcome.state).unwrap();
        outcome
    }

    pub fn screen(&self, local_time: &str) -> Screen {
        screen(&self.state(), &self.now(local_time))
    }

    fn state(&self) -> State {
        serde_json::from_str(&self.stored).unwrap()
    }

    pub fn now(&self, local_time: &str) -> Zoned {
        format!("{local_time}[{}]", self.time_zone).parse().unwrap()
    }
}
