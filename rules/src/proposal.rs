//! What Mavie proposes by themselves on the home: at most one a day, and only while the
//! home is calm. Never by a push.

use crate::{Screen, Situation, Sky, State, day_of, screen, sky, target_review};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// It is stored by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proposal {
    /// To move on two days a week from now on. The answers are [`Setting::TWO_DAYS`] and
    /// [`Setting::THREE_DAYS`].
    ///
    /// [`Setting::TWO_DAYS`]: crate::Setting::TWO_DAYS
    /// [`Setting::THREE_DAYS`]: crate::Setting::THREE_DAYS
    TwoDays,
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
/// A day that had one gets no other, also if that was answered, so that no new one comes up under
/// the finger that answered.
pub(crate) fn make(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    if state.workout_plan.has_turns() {
        state.plan_proposal = PlanProposal::Over;
    }
    // Travelling can bring back the day before.
    if state.proposed.is_some_and(|last| last.day >= today) {
        return;
    }
    let is_to_come =
        state.plan_proposal == PlanProposal::ToCome && !state.tour.speaks_of_plan(today);
    let plan = is_to_come.then_some(Proposal::WorkoutPlan);
    let Some(proposal) = target_review::due(state, today).or(plan) else {
        return;
    };
    if !screen(state, now).has_room_for(proposal, now) {
        return;
    }
    match proposal {
        Proposal::TwoDays => state.days_proposing_two += 1,
        Proposal::WorkoutPlan => state.plan_proposal = PlanProposal::Made,
    }
    state.proposed = Some(Proposed {
        day: today,
        proposal,
    });
}

/// The one that waits for an answer today, also while something else matters more.
pub(crate) fn standing(state: &State, today: Date) -> Option<Proposal> {
    let last = state.proposed.filter(|last| last.day == today)?;
    let is_answered = match last.proposal {
        // Any target that the owner sets says it, also in the settings.
        Proposal::TwoDays => state.settings.has_own_movement_target(),
        Proposal::WorkoutPlan => state.plan_proposal == PlanProposal::Over,
    };
    (!is_answered).then_some(last.proposal)
}

impl Screen {
    /// What to propose now, if anything. Only one can stand at a time.
    pub fn proposal(&self, now: &Zoned) -> Option<Proposal> {
        self.proposal.filter(|it| self.has_room_for(*it, now))
    }

    fn has_room_for(&self, proposal: Proposal, now: &Zoned) -> bool {
        let fits_today = match proposal {
            Proposal::TwoDays => true,
            // Also once an answer or a check-in covers it: such a day asks for less, not more.
            Proposal::WorkoutPlan => !self.comeback,
        };
        fits_today && self.is_calm(now)
    }

    /// Whether nothing on the home needs the owner now, so that there is room for a proposal.
    fn is_calm(&self, now: &Zoned) -> bool {
        let is_quiet = match self.situation(now) {
            Situation::OfficeDay
            | Situation::Question
            | Situation::Planned(_)
            | Situation::Moved
            | Situation::Skipped
            | Situation::HomeDay => true,
            Situation::Welcome(_)
            | Situation::Workout
            | Situation::Vacation(_)
            | Situation::Night
            | Situation::Comeback
            | Situation::GetUp(_)
            | Situation::Later => false,
        };
        // A check-in hides a Vacation, and keeps Mavie up at night, as a late Later does.
        is_quiet && !self.is_on_vacation() && sky(now) != Sky::Night
    }
}
