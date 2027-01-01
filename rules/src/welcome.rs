//! What a new owner goes through before anything else: what Mavie keeps about them, a few
//! questions about the settings, and pushes. Until it is over, nothing is sent, and no day counts.

use crate::{Screen, Settings, State, Tour, absence::Absences};
use jiff::{Zoned, civil::DateTime};
use serde::{Deserialize, Serialize};

/// Its screens, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WelcomeStep {
    /// What is stored, and who can reach it.
    About,
    HomeDays,
    Slots,
    /// After the slots, because longer ones may only fit once those are later.
    SilentHours,
    /// The bottle, and how many a day.
    Bottle,
    Pushes,
}

impl WelcomeStep {
    const ALL: [Self; 6] = [
        Self::About,
        Self::HomeDays,
        Self::Slots,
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
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Welcome {
    At(WelcomeStep),
    /// By the phone's clock, if it is known.
    Over(Option<DateTime>),
}

impl Default for Welcome {
    fn default() -> Self {
        Self::Over(None)
    }
}

impl Welcome {
    pub(crate) fn step(self) -> Option<WelcomeStep> {
        match self {
            Self::At(step) => Some(step),
            Self::Over(_) => None,
        }
    }

    pub(crate) fn ended_at(self) -> Option<DateTime> {
        match self {
            Self::At(_) => None,
            Self::Over(at) => at,
        }
    }

    pub(crate) fn go_to(&mut self, step: WelcomeStep) {
        if let Self::At(at) = self {
            *at = step;
        }
    }

    pub(crate) fn end(&mut self, now: &Zoned) {
        if let Self::At(_) = self {
            *self = Self::Over(Some(now.datetime()));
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
/// So neither a Lapse nor an Absence, nor the Target Review, ever counts a day before that.
pub(crate) fn arrive_anew(state: &mut State) {
    if state.welcome.step().is_some() {
        state.remembers_since = None;
        state.absences = Absences::default();
    }
}

impl Screen {
    /// Whether the app may ask for pushes, or say that they don't arrive. In the welcome they come
    /// last, and nothing interrupts the Tour.
    pub fn speaks_of_pushes(&self) -> bool {
        self.welcome.is_none_or(|step| step == WelcomeStep::Pushes) && !self.is_tour_due()
    }
}
