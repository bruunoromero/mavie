//! What Mavie proposes by themselves on the home: at most one a day, and only while the
//! home is calm. Never by a push.

use crate::{Screen, Situation, Sky, State, Theme, day_of, screen, sky, target_review};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proposal {
    /// To say what got boring, so that Mavie changes it. It takes the place of what the home says.
    BoredomQuestion,
    /// To move on two days a week from now on. The answers are [`Setting::TWO_DAYS`] and
    /// [`Setting::THREE_DAYS`].
    ///
    /// [`Setting::TWO_DAYS`]: crate::Setting::TWO_DAYS
    /// [`Setting::THREE_DAYS`]: crate::Setting::THREE_DAYS
    TwoDays,
    /// To go by this Theme until the fortnight ends.
    Theme(Theme),
}

/// The last one that was made. It waits until its day ends or the owner answers, and the home shows
/// a Theme only while its place is ticked.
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
    if !screen(state, now).has_room_for(proposal, now) {
        return;
    }
    match proposal {
        Proposal::BoredomQuestion => state.boredom.asked(today),
        Proposal::TwoDays => state.days_proposing_two += 1,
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
    let places = state.settings.movement_places;
    let theme = || state.themes.due(today, places).map(Proposal::Theme);
    boredom
        .or_else(|| target_review::due(state, today))
        .or_else(theme)
}

/// The one that the home shows today, also while something else matters more.
pub(crate) fn standing(state: &State, today: Date) -> Option<Proposal> {
    let places = state.settings.movement_places;
    unanswered(state, today).filter(|proposal| match proposal {
        // The owner may have said since that they don't use its place.
        Proposal::Theme(theme) => theme.can_be_done_at(places),
        Proposal::BoredomQuestion | Proposal::TwoDays => true,
    })
}

/// The one of today that can still be answered, whether or not the home shows it.
fn unanswered(state: &State, today: Date) -> Option<Proposal> {
    let last = state.proposed?;
    let is_over = match last.proposal {
        // Any target that the owner sets says it, also in the settings.
        Proposal::TwoDays => state.settings.has_own_movement_target(),
        Proposal::BoredomQuestion | Proposal::Theme(_) => last.answered,
    };
    (last.day == today && !is_over).then_some(last.proposal)
}

/// Tells whether `proposal` waited for an answer, which it doesn't any more. If not, the answer is
/// late or repeated, and must change nothing. An offered Theme waits also without its place: an app
/// that is still open on another device shows it.
pub(crate) fn take_answer(state: &mut State, proposal: Proposal, now: &Zoned) -> bool {
    let is_waiting = unanswered(state, day_of(now)) == Some(proposal);
    if let Some(last) = state.proposed.as_mut().filter(|_| is_waiting) {
        last.answered = true;
    }
    is_waiting
}

impl Screen {
    /// What to propose now, if anything. Only one can stand at a time.
    pub fn proposal(&self, now: &Zoned) -> Option<Proposal> {
        let boredom = self
            .asks_what_got_boring
            .then_some(Proposal::BoredomQuestion);
        let two_days = self.proposes_two_days.then_some(Proposal::TwoDays);
        let theme = self.offered_theme.map(Proposal::Theme);
        let proposal = boredom.or(two_days).or(theme)?;
        self.has_room_for(proposal, now).then_some(proposal)
    }

    /// The Boredom Question would cover the one that asks when the owner moves, which comes first.
    fn has_room_for(&self, proposal: Proposal, now: &Zoned) -> bool {
        let is_covering =
            proposal == Proposal::BoredomQuestion && self.situation(now) == Situation::Question;
        self.is_calm(now) && !is_covering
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
