//! What Mavie proposes by themselves on the home, and only while that is calm. Never by a push.

use crate::{Screen, Situation, Sky, State, day_of, screen, sky};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// It is stored by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proposal {
    /// To make a Workout Plan. Either answer is [`Action::AnswerPlanProposal`].
    ///
    /// [`Action::AnswerPlanProposal`]: crate::Action::AnswerPlanProposal
    WorkoutPlan,
}

/// How far the one of a Workout Plan is, which comes once ever.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PlanProposal {
    #[default]
    ToCome,
    /// It stands until its day ends.
    Made,
    /// The owner answered it, or knows the way to a Routine of their own.
    Over,
}

/// The last one that was made. It waits until its day ends or the owner answers.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Proposed {
    day: Date,
    proposal: Proposal,
}

/// Call it once the owner did something or opened the app, after that changed everything else.
pub(crate) fn make(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if state.workout_plan.has_turns() {
        state.plan_proposal = PlanProposal::Over;
    }
    let is_to_come =
        state.plan_proposal == PlanProposal::ToCome && !state.tour.speaks_of_plan(today);
    if is_to_come && screen(state, now).has_room_for_proposal(now) {
        state.plan_proposal = PlanProposal::Made;
        state.proposed = Some(Proposed {
            day: today,
            proposal: Proposal::WorkoutPlan,
        });
    }
}

/// The one that waits for an answer today, also while something else matters more.
pub(crate) fn standing(state: &State, today: Date) -> Option<Proposal> {
    let last = state.proposed.filter(|last| last.day == today)?;
    (state.plan_proposal != PlanProposal::Over).then_some(last.proposal)
}

impl Screen {
    /// What to propose now, if anything.
    pub fn proposal(&self, now: &Zoned) -> Option<Proposal> {
        self.proposal.filter(|_| self.has_room_for_proposal(now))
    }

    /// None on the day of a Comeback, also once a skip or a check-in covers that: such a day asks
    /// for less, not more.
    fn has_room_for_proposal(&self, now: &Zoned) -> bool {
        !self.comeback && self.is_calm(now)
    }

    /// Whether nothing on the home needs the owner now, so that there is room for a proposal.
    fn is_calm(&self, now: &Zoned) -> bool {
        let is_quiet = match self.situation(now) {
            Situation::FreeDay | Situation::Planned(_) | Situation::Moved | Situation::Skipped => {
                true
            }
            Situation::Welcome(_)
            | Situation::Workout
            | Situation::Vacation(_)
            | Situation::Night
            | Situation::AskWeek
            | Situation::Comeback
            | Situation::GetUp
            | Situation::Later => false,
        };
        // A check-in hides a Vacation, and keeps Mavie up at night, as a late Later does.
        is_quiet && !self.is_on_vacation() && sky(now) != Sky::Night
    }
}
