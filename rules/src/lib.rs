//! Every behaviour of Mavie, in plain Rust.
//!
//! [`handle`] is the only way anything changes and [`screen`] is the only way to
//! see the result. This library knows nothing about Cloudflare, HTTP, push or
//! screens (ADR-0002). Time and random choices are always passed in, never read here.

use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const DAY_ENDS_AT_HOUR: i64 = 4;
/// Long enough that a late push still shows up, as late.
const TEST_USEFUL_FOR: Duration = Duration::from_secs(60 * 60);

/// One area of healthy living the app helps with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    Movement,
}

/// Something the owner did in the app. The frontend sends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    CheckIn(Habit),
    /// Takes back today's check-in.
    UndoCheckIn(Habit),
    /// Asks for one push right now, to see whether it arrives.
    SendTest,
}

/// Something the rules react to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Owner(Action),
    /// The wake time asked for in [`Outcome::next_wake`] came. It can arrive late or twice.
    AlarmFired,
}

/// Everything Mavie remembers. Callers store it as they get it and never look inside.
///
/// It outlives every version of this code, so what was stored must stay readable:
/// a new field needs a default, and a stored name keeps its meaning.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    check_ins: Vec<CheckIn>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct CheckIn {
    habit: Habit,
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
}

impl CheckIn {
    fn today(habit: Habit, now: &Zoned) -> Self {
        Self {
            habit,
            day: day_of(now),
        }
    }
}

/// A page of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Home,
    /// Where the owner allows notifications and tests them.
    Notifications,
}

/// What a push says. The phone has the words, in `push` in `frontend/locales/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
    Test,
}

/// A push to send. As JSON, it is exactly what the phone receives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Nudge {
    pub message: Message,
    /// What tapping it shows.
    pub opens: Page,
    /// How long it is still worth delivering to a phone that was out of reach.
    #[serde(skip)]
    pub useful_for: Duration,
}

/// What the caller must do after an event: store the state, send the nudges and
/// replace any pending alarm with the next wake time.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub state: State,
    pub nudges: Vec<Nudge>,
    pub next_wake: Option<Timestamp>,
}

/// What the owner sees. The backend sends it and the frontend renders it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    /// The day it was made for.
    pub day: Date,
    pub habit: Habit,
    /// Whether `habit` has a check-in today.
    pub checked_in: bool,
}

impl Screen {
    /// Whether it is still about today. If not, it must not be shown any more.
    pub fn is_for(&self, now: &Zoned) -> bool {
        self.day == day_of(now)
    }

    /// Whether this newer screen proves that `action`, taken at `at`, was not saved.
    /// Another day's screen proves nothing.
    pub fn lacks(&self, action: Action, at: &Zoned) -> bool {
        let is_missing = match action {
            Action::CheckIn(habit) => habit == self.habit && !self.checked_in,
            Action::UndoCheckIn(habit) => habit == self.habit && self.checked_in,
            // No screen shows test pushes, so none can tell.
            Action::SendTest => false,
        };
        self.is_for(at) && is_missing
    }
}

/// Applies one event. `now` carries the owner's time zone.
///
/// Repeating an event is harmless: requests are retried and alarms can fire twice.
pub fn handle(mut state: State, now: &Zoned, event: Event) -> Outcome {
    let mut nudges = Vec::new();
    match event {
        Event::Owner(Action::CheckIn(habit)) => {
            let check_in = CheckIn::today(habit, now);
            if !state.check_ins.contains(&check_in) {
                state.check_ins.push(check_in);
            }
        }
        Event::Owner(Action::UndoCheckIn(habit)) => {
            let undone = CheckIn::today(habit, now);
            state.check_ins.retain(|check_in| *check_in != undone);
        }
        Event::Owner(Action::SendTest) => nudges.push(Nudge {
            message: Message::Test,
            opens: Page::Notifications,
            useful_for: TEST_USEFUL_FOR,
        }),
        Event::AlarmFired => {}
    }
    Outcome {
        state,
        nudges,
        next_wake: None,
    }
}

/// Decides what the screen shows. Read-only.
pub fn screen(state: &State, now: &Zoned) -> Screen {
    let habit = Habit::Movement;
    Screen {
        day: day_of(now),
        habit,
        checked_in: state.check_ins.contains(&CheckIn::today(habit, now)),
    }
}

/// The day the owner is living, which ends at 04:00 local time instead of midnight.
fn day_of(now: &Zoned) -> Date {
    now.datetime()
        .saturating_sub(DAY_ENDS_AT_HOUR.hours())
        .date()
}
