//! What Mavie proposes by themselves on the home: at most one a day, and only while the
//! home is calm. Never by a push.

use crate::{Screen, Situation, Sky, State, Theme, day_of, screen, sky};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proposal {
    /// To say what got boring, so that Mavie changes it. It takes the place of what the home says.
    BoredomQuestion,
    /// To go by this Theme until the fortnight ends.
    Theme(Theme),
}

/// The last one that was made. It stands until its day ends or the owner answers.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Proposed {
    day: Date,
    proposal: Proposal,
    #[serde(default)]
    answered: bool,
}

/// Call it once the owner did something or opened the app, after that changed everything else.
/// A day that had one gets no other, also if that was answered, so that no new one comes up under
/// the finger that answered. `is_opening` is whether they just opened the app.
pub(crate) fn make(state: &mut State, is_opening: bool, now: &Zoned) {
    let today = day_of(now);
    // Travelling can bring back the day before.
    if state.proposed.is_some_and(|last| last.day >= today) {
        return;
    }
    let Some(proposal) = due(state, today) else {
        return;
    };
    // It takes the place of what the home says, so it never comes up as the answer to a tap.
    if proposal == Proposal::BoredomQuestion && !is_opening {
        return;
    }
    if !screen(state, now).is_calm(now) {
        return;
    }
    match proposal {
        Proposal::BoredomQuestion => state.boredom.asked(today),
        Proposal::Theme(theme) => state.themes.take_turn(theme, today),
    }
    state.proposed = Some(Proposed {
        day: today,
        proposal,
        answered: false,
    });
}

/// The one that matters most, if there are several.
fn due(state: &State, today: Date) -> Option<Proposal> {
    let boredom = state
        .boredom
        .is_due(today)
        .then_some(Proposal::BoredomQuestion);
    boredom.or_else(|| state.themes.due(today).map(Proposal::Theme))
}

/// The one that waits for an answer today, also while something else matters more.
pub(crate) fn standing(state: &State, today: Date) -> Option<Proposal> {
    let last = state.proposed?;
    (last.day == today && !last.answered).then_some(last.proposal)
}

/// Tells whether `proposal` was standing, which it isn't any more. If not, the answer is late or
/// repeated, and must change nothing.
pub(crate) fn take_answer(state: &mut State, proposal: Proposal, now: &Zoned) -> bool {
    let is_standing = standing(state, day_of(now)) == Some(proposal);
    if let Some(last) = state.proposed.as_mut().filter(|_| is_standing) {
        last.answered = true;
    }
    is_standing
}

impl Screen {
    /// What to propose now, if anything. Only one can stand at a time.
    pub fn proposal(&self, now: &Zoned) -> Option<Proposal> {
        let boredom = self
            .asks_what_got_boring
            .then_some(Proposal::BoredomQuestion);
        let theme = self.offered_theme.map(Proposal::Theme);
        boredom.or(theme).filter(|_| self.is_calm(now))
    }

    /// Whether nothing on the home needs the owner now, so that there is room for a proposal.
    pub(crate) fn is_calm(&self, now: &Zoned) -> bool {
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
