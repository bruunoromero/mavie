//! What the owner sees.

use crate::{
    Action, Celebration, Exercise, Fuel, FuelDraft, FuelId, FuelRefusal, Habit, MealAnswer,
    Permission, PlannedDay, Proposal, PushRepair, PushTrouble, Routine, RoutineChange,
    RoutineDraft, RoutineId, Settings, State, WelcomeStep, WorkoutId, comeback, counted,
    counted::Counted, day_of, days, days_moved, fuel, later, later::LaterShown, nudges,
    own_exercises, proposal, routine, sky::NIGHT_FROM, timestamp, tiny_version, vacation, water,
    workout, workout::RunningWorkout,
};
use jiff::{SignedDuration, Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How soon a check-in must be confirmed to be celebrated. Long enough for the app to lose
/// the answer and ask once more.
const CELEBRATED_WITHIN: SignedDuration = SignedDuration::from_secs(10);

/// How long the undo of a [`Bottle`](Action::AddBottle) is offered, beside Mavie's words about it.
pub const BOTTLE_UNDO_OFFERED_FOR: Duration = Duration::from_secs(10);

/// What the owner sees. The backend sends it and the frontend renders it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    /// The day it was made for.
    pub day: Date,
    /// Where a new owner is in the welcome, until it is over.
    pub welcome: Option<WelcomeStep>,
    /// Whether the Tour is still to come. When to show it is up to [`Screen::is_tour_due`].
    pub(crate) has_tour: bool,
    pub habit: Habit,
    /// Whether `habit` has a check-in today.
    pub checked_in: bool,
    /// What makes today count. When it can be taken back is up to [`Screen::undo`].
    pub(crate) counted: Vec<Counted>,
    /// When to show it is up to [`Screen::workout`].
    pub(crate) workout: Option<RunningWorkout>,
    /// Whether pushes no longer reach the phone that last asked for them.
    pushes_broken: bool,
    /// The owner's live notes to themselves, newest first.
    pub fuel: Vec<Fuel>,
    /// Recently deleted notes that can still be restored, newest first.
    pub deleted_fuel: Vec<Fuel>,
    /// The Workout Plan, the oldest first.
    pub routines: Vec<Routine>,
    /// The one of `routines` whose turn it is.
    pub(crate) next_routine: Option<RoutineId>,
    /// The same if nothing is left of the Workout that runs.
    pub(crate) next_routine_without_workout: Option<RoutineId>,
    /// Those that the owner added to the list, the newest first.
    pub own_exercises: Vec<Exercise>,
    /// How many days of this week, Monday to Sunday, have a check-in for Movement.
    pub(crate) days_moved: usize,
    /// The one of `fuel` to show on the home.
    pub(crate) note_of_day: Option<FuelId>,
    /// That of the newest check-in. When to show it is up to [`Screen::celebration`]
    /// and [`Screen::todays_celebration`].
    last_celebration: Option<Celebration>,
    /// Today and the next seven days, in order, which are all the owner can change.
    pub(crate) days: Vec<PlannedDay>,
    /// Whether the owner still has to say when they move, with [`Action::ConfirmWeek`]. Until then
    /// the week in `settings` is what Mavie suggests.
    pub asks_for_week: bool,
    /// Whether the owner said "not today", also while something else matters more.
    pub skipped: bool,
    /// The first day after the Vacation that today belongs to, if there is one.
    pub(crate) back_on: Option<Date>,
    /// Whether today is the day back from one, and the greeting isn't over. When to say it is up to
    /// [`Screen::greets_back`].
    pub(crate) is_greeting_due: bool,
    /// Whether there is a phone that gets pushes, as far as the backend knows.
    pub gets_pushes: bool,
    /// When the last of today's Nudges goes out that were still to come, if there is a phone
    /// that gets it.
    pub(crate) last_nudge: Option<Timestamp>,
    /// The last Later, for as long as it matters when it is time.
    pub(crate) later: Option<LaterShown>,
    /// Whether today is a Movement Day in a Lapse.
    pub(crate) comeback: bool,
    /// The one of `routines` that a Comeback suggests, whether or not there is one today.
    pub(crate) tiny_routine: Option<RoutineId>,
    /// The one of `fuel` that the Comeback leads with.
    pub(crate) note_of_comeback: Option<FuelId>,
    /// How many bottles of water the owner had today.
    pub bottles: u8,
    /// How the owner ate today, if they said so.
    pub meal_answer: Option<MealAnswer>,
    /// What the owner can set.
    pub settings: Settings,
    /// Until when Mavie doesn't sleep because of the time of today, if that is late.
    pub(crate) up_until: Option<Timestamp>,
    /// What waits for an answer today. When to show it is up to [`Screen::proposal`].
    pub(crate) proposal: Option<Proposal>,
}

impl Screen {
    /// What to tell the owner about pushes on this device, whatever page is open.
    /// `had_pushes` is whether it ever was subscribed.
    pub fn push_trouble(&self, permission: Permission, had_pushes: bool) -> Option<PushTrouble> {
        match permission {
            Permission::Subscribed => self.pushes_broken.then_some(PushTrouble::Gone),
            Permission::NotSubscribed => Some(PushTrouble::NotSubscribed),
            Permission::NotAsked => had_pushes.then_some(PushTrouble::Withdrawn),
            Permission::Blocked => had_pushes.then_some(PushTrouble::Blocked),
        }
    }

    /// What a tap on the button next to a [`PushTrouble`] must do.
    pub fn push_repair(&self) -> PushRepair {
        if self.pushes_broken {
            PushRepair::SubscribeAnew
        } else {
            PushRepair::Subscribe
        }
    }

    /// The places for flowers on the hill, in order, and whether each is in bloom or a bud.
    ///
    /// There is always a bud for today until the owner moved, so that undoing the check-in
    /// finds one again. It says nothing about the days before, and neither may anything else. In a
    /// Vacation nothing is to come, so there are no buds.
    pub fn flowers(&self) -> Vec<bool> {
        let today = usize::from(!self.checked_in);
        let places = if self.is_on_vacation() {
            self.days_moved
        } else {
            usize::from(self.flowers_wanted()).max(self.days_moved + today)
        };
        (0..places).map(|place| place < self.days_moved).collect()
    }

    /// For how many the hill has room: the target, once the owner said when they move. What they
    /// try out before must not move the hill.
    pub(crate) fn flowers_wanted(&self) -> u8 {
        let is_suggested = self.asks_for_week || self.welcome.is_some();
        let suggested = || Settings::default().movement_target();
        if is_suggested {
            suggested()
        } else {
            self.settings.movement_target()
        }
    }

    /// How to celebrate `action`, taken at `at`, now that this newer screen shows that it was
    /// saved. Only what made its day count is celebrated, only on that day and never long after it.
    pub fn celebration(&self, action: &Action, at: &Zoned, now: &Zoned) -> Option<Celebration> {
        let is_celebrated = match action {
            Action::CheckIn(habit) => {
                *habit == self.habit
                    && self.is_for(at)
                    && self.counted.first() == Some(&Counted::CheckIn)
            }
            Action::FinishWorkout { id, day } => {
                *day == self.day && self.is_for(at) && self.began_with_workout(*id)
            }
            _ => false,
        };
        let is_in_time = now.duration_since(at) <= CELEBRATED_WITHIN;
        self.todays_celebration()
            .filter(|_| is_celebrated && is_in_time)
    }

    /// How it was celebrated that today counts, for as long as it does. A Workout that ended by
    /// itself wasn't.
    pub fn todays_celebration(&self) -> Option<Celebration> {
        let was_celebrated = match self.counted.first()? {
            Counted::CheckIn => true,
            Counted::Workout { was_forgotten, .. } => !was_forgotten,
        };
        self.last_celebration.filter(|_| was_celebrated)
    }

    /// Why `draft` can't be saved as it is now, or `None` if it can.
    pub fn fuel_refusal(&self, draft: &FuelDraft) -> Option<FuelRefusal> {
        fuel::refusal(draft, &self.fuel, &self.deleted_fuel)
    }

    /// Turns `draft` into a change of what is there now, for when the owner knows that the
    /// note was changed or deleted and wants to save their text anyway. For a note that is
    /// gone, that is a new note with `new_id`.
    pub fn overrule_fuel(&self, draft: &FuelDraft, new_id: FuelId) -> FuelDraft {
        let note = self.notes().find(|note| note.id == draft.id);
        let mut anyway = note.map_or_else(|| FuelDraft::new(new_id), FuelDraft::edit);
        anyway.text.clone_from(&draft.text);
        anyway
    }

    /// Whether `draft` is saved just as it is here.
    pub fn has_fuel(&self, draft: &FuelDraft) -> bool {
        self.notes()
            .any(|note| note.id == draft.id && note.text == draft.text.trim())
    }

    /// Whether `draft` has words that are saved nowhere else and must be kept, also when
    /// its note was deleted.
    pub fn needs_draft(&self, draft: &FuelDraft) -> bool {
        draft.is_changed() && !self.has_fuel(draft)
    }

    /// Whether an unfinished `draft` is found again by writing a new note, because there is
    /// no note in the list to find it at.
    pub fn continues_as_new(&self, draft: &FuelDraft) -> bool {
        draft.is_changed() && !self.notes().any(|note| note.id == draft.id)
    }

    /// Whether to invite the owner to write their first note.
    pub fn asks_for_first_fuel(&self) -> bool {
        self.fuel.is_empty()
    }

    pub(crate) fn notes(&self) -> impl Iterator<Item = &Fuel> {
        self.fuel.iter()
    }

    /// Begins a Routine without exercises. `name` makes the name of one out of its letter.
    pub fn new_routine(&self, id: RoutineId, name: impl Fn(&str) -> String) -> RoutineDraft {
        RoutineDraft::new(id, routine::free_name(&self.routines, name))
    }

    pub fn routine(&self, id: RoutineId) -> Option<&Routine> {
        self.routines.iter().find(|it| it.id == id)
    }

    /// What is picked, for the Routine as it is here: another device may have changed it since.
    /// What both did is in it then. `None` if there is nothing left to save.
    pub fn go_on_with(&self, draft: RoutineDraft) -> Option<RoutineDraft> {
        let stored = self.routine(draft.id());
        draft.go_on(stored)
    }

    /// The one of the owner's own that has this name, but for accents, capitals and spaces.
    pub fn own_exercise(&self, name: &str) -> Option<&Exercise> {
        let is_it =
            |it: &&Exercise| matches!(it, Exercise::Own(own) if own_exercises::is_same(own, name));
        self.own_exercises.iter().find(is_it)
    }

    /// Whether it is still about today. If not, it must not be shown any more.
    pub fn is_for(&self, now: &Zoned) -> bool {
        self.day == day_of(now)
    }

    /// Whether this newer screen proves that `action`, taken at `at`, was not saved.
    /// About a check-in, another day's screen proves nothing. Notes belong to no day,
    /// and what a day is stays the same whenever it is asked.
    pub fn lacks(&self, action: &Action, at: &Zoned) -> bool {
        match action {
            Action::WriteFuel(draft) => !self.has_fuel(draft),
            Action::DeleteFuel(id) => self.notes().any(|note| note.id == *id),
            Action::RestoreFuel(id) => !self.notes().any(|note| note.id == *id),
            Action::SetDay { day, to } => self.lacks_day(*day, *to),
            Action::ConfirmWeek => self.asks_for_week,
            Action::AddBottle { day, makes: count } | Action::UndoBottle { day, leaves: count } => {
                *day == self.day && self.bottles != water::bounded(*count)
            }
            Action::WriteRoutine(change) => self.routine(change.after.id) != Some(&change.after),
            Action::DeleteRoutine(routine) => self.routine(routine.id).is_some(),
            Action::CreateExercise(name) => self.own_exercise(name).is_none(),
            Action::AnswerPlanProposal => self.proposal == Some(Proposal::WorkoutPlan),
            // Another device may have ended it.
            Action::Welcome(step) => self.welcome.is_some_and(|it| it != *step),
            Action::EndWelcome => self.welcome.is_some(),
            Action::EndTour => self.has_tour,
            Action::Set(setting) => !self.settings.has(*setting),
            Action::AnswerMeals { day, answer } => {
                self.day == *day && self.meal_answer != Some(*answer)
            }
            // Only a day that is still ahead can be shown as the day back.
            Action::GoOnVacation { back } => *back > self.day && self.back_on != Some(*back),
            Action::EndVacation => self.is_on_vacation(),
            // The day of its start can be over.
            Action::FinishWorkout { id, day } => {
                self.shows_workout(*id) || (*day == self.day && !self.counts_workout(*id))
            }
            Action::DiscardWorkout { id, .. } => self.shows_workout(*id) || self.has_forgotten(*id),
            // Nothing tells what is in one that is over, or whether it ended on another day.
            Action::SaveWorkout(saved) => match &self.workout {
                Some(it) if it.id == saved.id => saved.is_ahead_of(it),
                _ => saved.day == self.day && !self.counts_workout(saved.id),
            },
            _ if !self.is_for(at) => false,
            // Another one that runs says why this one doesn't.
            Action::StartWorkout { id, .. } => self.workout.is_none() && !self.counts_workout(*id),
            Action::CheckIn(habit) => *habit == self.habit && !self.checked_in,
            Action::UndoCheckIn(habit) => {
                *habit == self.habit && self.counted.contains(&Counted::CheckIn)
            }
            Action::UndoWorkout(id) => self.counts_workout(*id),
            Action::Skip => !self.skipped,
            Action::TakeBackSkip => self.skipped,
            // These hide a Later, so nothing proves that it is missing.
            Action::Later if self.checked_in || self.is_on_vacation() || self.time().is_none() => {
                false
            }
            Action::Later => self.later.is_none_or(|later| !later.is_running(at)),
        }
    }

    fn shows_workout(&self, id: WorkoutId) -> bool {
        self.workout.as_ref().is_some_and(|it| it.id == id)
    }

    /// Whether `action` came too late to do anything, and trying again won't help: the note
    /// to bring back is gone for good.
    pub fn is_too_late(&self, action: &Action) -> bool {
        let Action::RestoreFuel(id) = action else {
            return false;
        };
        !self.deleted_fuel.iter().any(|fuel| fuel.id == *id)
            && !self.notes().any(|note| note.id == *id)
    }

    /// Whether `action` did nothing because another device changed the same thing before.
    pub fn is_overtaken(&self, action: &Action) -> bool {
        match action {
            Action::WriteRoutine(RoutineChange { before, after }) => {
                let stored = self.routine(after.id);
                stored != before.as_ref() && stored != Some(after)
            }
            Action::DeleteRoutine(routine) => {
                self.routine(routine.id).is_some_and(|it| it != routine)
            }
            _ => false,
        }
    }
}

/// When the last nudge of today is over, if that is after Mavie would go to sleep.
fn up_until(state: &State, now: &Zoned) -> Option<Timestamp> {
    let night = timestamp(day_of(now), NIGHT_FROM, now)?;
    nudges::last_useful_until(state, now).filter(|until| *until > night)
}

/// Decides what the screen shows. Read-only.
pub fn screen(state: &State, now: &Zoned) -> Screen {
    // Its alarm can be late.
    let mut state = state.clone();
    workout::end_forgotten(&mut state, now);
    let state = &state;
    let habit = Habit::Movement;
    let counted = counted::on(state, day_of(now));
    let gets_pushes = state.phone.is_some_and(|phone| !phone.gone);
    Screen {
        day: day_of(now),
        welcome: state.welcome.step(),
        has_tour: state.tour.is_to_come(),
        habit,
        checked_in: !counted.is_empty(),
        counted,
        workout: workout::shown(state),
        pushes_broken: state.phone.is_some_and(|phone| phone.gone),
        fuel: state.fuel.notes(),
        deleted_fuel: state.fuel.deleted(now),
        routines: state.workout_plan.all().to_vec(),
        next_routine: state.workout_plan.next(state.workouts.routines_started()),
        next_routine_without_workout: state.workout_plan.next(state.workouts.routines_finished()),
        own_exercises: state.own_exercises.all(),
        days_moved: days_moved(state, day_of(now)),
        note_of_day: state.notes_of_days.on(day_of(now), &state.fuel),
        last_celebration: state.last_celebration,
        days: days::changeable(state, day_of(now)),
        asks_for_week: !state.knows_week && state.welcome.step().is_none(),
        skipped: state.skips.on(day_of(now)) == Some(true),
        back_on: vacation::back_on(state, day_of(now)),
        is_greeting_due: vacation::greets_on(state, day_of(now)),
        gets_pushes,
        last_nudge: nudges::last_today(state, now).filter(|_| gets_pushes),
        later: later::shown(state, gets_pushes, now),
        comeback: comeback::is_due(state, day_of(now)),
        tiny_routine: tiny_version::suggested(state, day_of(now)).map(|it| it.id),
        note_of_comeback: comeback::note(state, day_of(now)),
        bottles: state.bottles.on(day_of(now)),
        meal_answer: state.meals.on(day_of(now)),
        settings: state.settings.clone(),
        up_until: up_until(state, now),
        proposal: proposal::standing(state, day_of(now)),
    }
}
