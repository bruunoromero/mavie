//! What a new owner goes through before anything else: what Mavie keeps about them, a few
//! questions about the settings, and pushes. Until it is over, nothing is sent, and no day counts.

use crate::{Screen, Settings, State, Tour, days};
use jiff::Zoned;
use serde::{Deserialize, Serialize};

/// Its screens, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WelcomeStep {
    /// What is stored, and who can reach it.
    About,
    /// On which weekdays the owner moves, and when.
    MovementDays,
    /// After the times, because longer ones may only fit once those are later.
    SilentHours,
    /// The bottle, and how many a day.
    Bottle,
    Pushes,
}

impl WelcomeStep {
    const ALL: [Self; 5] = [
        Self::About,
        Self::MovementDays,
        Self::SilentHours,
        Self::Bottle,
        Self::Pushes,
    ];

    /// `None` after the last, which [`Action::EndWelcome`](crate::Action::EndWelcome) follows.
    pub fn next(self) -> Option<Self> {
        let mut steps = Self::ALL.into_iter().skip_while(move |it| *it != self);
        steps.nth(1)
    }

    pub fn before(self) -> Option<Self> {
        let steps = Self::ALL.into_iter();
        steps.take_while(|it| *it != self).last()
    }
}

/// Whoever has a state from before there was one is through it, which is why that is the default.
/// A new owner starts with [`State::of_new_owner`].
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Welcome {
    At(WelcomeStep),
    #[default]
    Over,
}

impl Welcome {
    pub(crate) fn step(self) -> Option<WelcomeStep> {
        match self {
            Self::At(step) => Some(step),
            Self::Over => None,
        }
    }

    pub(crate) fn go_to(&mut self, step: WelcomeStep) {
        if let Self::At(at) = self {
            *at = step;
        }
    }
}

impl State {
    /// For whoever signs in for the first time.
    pub fn of_new_owner() -> Self {
        Self {
            welcome: Welcome::At(WelcomeStep::About),
            tour: Tour::ToCome,
            settings: Settings::of_new_owner(),
            ..Self::default()
        }
    }
}

/// Until it is over, each event finds an owner who just arrived, and so does the one that ends it.
/// So no Lapse ever counts a day before that.
pub(crate) fn arrive_anew(state: &mut State) {
    if state.welcome.step().is_some() {
        state.remembers_since = None;
    }
}

/// What the settings say about the week is the owner's from then on.
pub(crate) fn end(state: &mut State, now: &Zoned) {
    if state.welcome.step().is_some() {
        state.welcome = Welcome::Over;
        days::learn_week(state, now);
    }
}

impl Screen {
    /// Whether the app may ask for pushes, or say that they don't arrive. In the welcome they come
    /// last, and nothing interrupts the Tour.
    pub fn speaks_of_pushes(&self) -> bool {
        self.welcome.is_none_or(|step| step == WelcomeStep::Pushes) && !self.is_tour_due()
    }
}
