//! What Mavie proposes by themselves on the home: at most one a day, and only while the
//! home is calm. Never by a push.

use crate::{Screen, Situation, Sky, State, Theme, day_of, screen, sky, target_review};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proposal {
    /// To move on two days a week from now on. The answers are [`Setting::TWO_DAYS`] and
    /// [`Setting::THREE_DAYS`].
    ///
    /// [`Setting::TWO_DAYS`]: crate::Setting::TWO_DAYS
    /// [`Setting::THREE_DAYS`]: crate::Setting::THREE_DAYS
    TwoDays,
}

/// As it is stored. It outlives the ones that Mavie doesn't make any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Known {
    /// Only from an older version.
    BoredomQuestion,
    TwoDays,
    /// Only from an older version.
    Theme(Theme),
}

/// The last one that was made. It waits until its day ends or the owner answers.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Proposed {
    day: Date,
    proposal: Known,
    /// Only for one from an older version.
    #[serde(default)]
    answered: bool,
}

/// Call it once the owner did something or opened the app, after that changed everything else.
/// A day that had one gets no other, also if that was answered, so that no new one comes up under
/// the finger that answered.
pub(crate) fn make(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    // Travelling can bring back the day before.
    if state.proposed.is_some_and(|last| last.day >= today) {
        return;
    }
    let Some(proposal) = target_review::due(state, today) else {
        return;
    };
    if !screen(state, now).is_calm(now) {
        return;
    }
    let proposal = match proposal {
        Proposal::TwoDays => {
            state.days_proposing_two += 1;
            Known::TwoDays
        }
    };
    state.proposed = Some(Proposed {
        day: today,
        proposal,
        answered: false,
    });
}

/// The one that waits for an answer today, also while something else matters more.
pub(crate) fn standing(state: &State, today: Date) -> Option<Proposal> {
    let last = state.proposed.filter(|last| last.day == today)?;
    match last.proposal {
        // Any target that the owner sets says it, also in the settings.
        Known::TwoDays => (!state.settings.has_own_movement_target()).then_some(Proposal::TwoDays),
        Known::BoredomQuestion | Known::Theme(_) => None,
    }
}

/// Tells whether an older version asked what got boring today, and nobody answered yet. From now
/// on it is answered.
pub(crate) fn take_answer_to_boredom(state: &mut State, now: &Zoned) -> bool {
    let today = day_of(now);
    let waiting = state.proposed.as_mut().filter(|last| {
        last.day == today && last.proposal == Known::BoredomQuestion && !last.answered
    });
    waiting.map(|last| last.answered = true).is_some()
}

impl Screen {
    /// What to propose now, if anything. Only one can stand at a time.
    pub fn proposal(&self, now: &Zoned) -> Option<Proposal> {
        let is_there = self.proposes_two_days && self.is_calm(now);
        is_there.then_some(Proposal::TwoDays)
    }

    /// Whether nothing on the home needs the owner now, so that there is room for a proposal.
    fn is_calm(&self, now: &Zoned) -> bool {
        let is_quiet = match self.situation(now) {
            Situation::OfficeDay
            | Situation::Question
            | Situation::Planned(_)
            | Situation::Started
            | Situation::Skipped
            | Situation::HomeDay => true,
            Situation::Night
            | Situation::Comeback
            | Situation::GetUp(_)
            | Situation::OnTheWay
            | Situation::Tiny(_)
            | Situation::InMeeting
            | Situation::Resting
            | Situation::Unplanned => false,
        };
        // A check-in, or a late meeting, keeps Mavie up.
        is_quiet && sky(now) != Sky::Night
    }
}
