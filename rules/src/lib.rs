//! Every behaviour of Mavie, in plain Rust.
//!
//! [`handle`] is the only way anything changes and [`screen`] is the only way to
//! see the result. This library decides what each push says and when, but knows nothing
//! about sending it, Cloudflare, HTTP or how a screen is drawn (ADR-0002). Time and random
//! choices are always passed in, never read here.

mod absence;
mod by_day;
mod celebration;
mod chance;
mod clock;
mod comeback;
mod counted;
mod days;
mod different_day;
mod exercise;
mod fuel;
mod giving_way;
mod in_bloom;
mod invitation;
mod later;
mod meal_push;
mod meals;
mod morning_push;
mod moved_slot;
mod movement_place;
mod note_of_day;
mod nudge_notes;
mod nudges;
mod own_exercises;
mod page;
mod proposal;
mod push;
mod push_permission;
mod question;
mod routine;
mod screen;
mod settings;
mod situation;
mod skip;
mod sky;
mod target_review;
mod tiny_version;
mod tour;
mod turns;
mod usage;
mod vacation;
mod water;
mod water_nudges;
mod weight;
mod welcome;
mod wordings;
mod workout;

use absence::Absences;
pub use celebration::Celebration;
pub use clock::Silence;
pub use clock::day_of;
use clock::{day_at, next_of, on_day, timestamp};
use comeback::ComebackNotes;
pub use counted::Undo;
pub use days::{DayKind, HomeWeekdays, PlannedDay, Weekday};
use days::{Days, HomeWeekdaysBefore};
pub use exercise::{Amount, AmountPart, Exercise, ExerciseGroup, Step};
use fuel::Notes;
pub use fuel::{Fuel, FuelDraft, FuelId, FuelRefusal};
pub use in_bloom::InBloom;
pub use invitation::{HostAction, Invitation, address_to_invite, is_same_address};
use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{Date, DateTime},
};
use later::Later;
use meal_push::MealPush;
use meals::Meals;
pub use meals::{MealAnswer, MealView, WayToMeals};
use morning_push::MorningPush;
use moved_slot::SetAside;
pub use movement_place::MovementPlace;
use note_of_day::NotesOfDays;
use nudge_notes::NudgeNotes;
use nudges::Nudges;
use own_exercises::OwnExercises;
pub use own_exercises::{ExerciseSearch, NewExercise};
pub use page::{FROM_PUSH, Page};
pub use proposal::Proposal;
use proposal::{PlanProposal, Proposed};
pub use push::{Message, Push};
pub use push_permission::{Permission, PushInvitation, PushRepair, PushTrouble};
use question::Answers;
pub use question::{Answer, MovementSlot};
use routine::WorkoutPlan;
pub use routine::{Routine, RoutineChange, RoutineDraft, RoutineExercise, RoutineId};
pub use screen::{BOTTLE_UNDO_OFFERED_FOR, Screen, screen};
use serde::{Deserialize, Serialize};
pub use settings::{Clash, Conflict, Setting, Settings, SlotTimes, WaterTimes};
pub use situation::Situation;
pub use sky::{Mood, Sky, mood, next_moment, sky};
use std::collections::BTreeSet;
use tiny_version::LastTiny;
use tour::Tour;
use usage::Usage;
pub use usage::UsageEvent;
use vacation::Vacations;
pub use water::BottleResponse;
use water::Bottles;
use water_nudges::WaterNudges;
pub use water_nudges::WaterTime;
pub use weight::{NotAWeight, Weight};
use welcome::Welcome;
pub use welcome::WelcomeStep;
use wordings::Wordings;
use workout::Workouts;
pub use workout::{RunningWorkout, Suggestion, TrackedSet, WorkoutExercise, WorkoutId};

/// One area of healthy living the app helps with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    Movement,
}

/// Something the owner did in the app. The frontend sends it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Says that the owner moved without the app.
    CheckIn(Habit),
    /// Takes back what [`Action::CheckIn`] said today. A Workout still makes the day count.
    UndoCheckIn(Habit),
    /// Takes back one that made its day count, with all that was tracked in it. The app sends what
    /// [`Screen::undo`] says.
    UndoWorkout(WorkoutId),
    /// Starts a Workout, which counts only once it is finished. It changes nothing while another
    /// one runs.
    StartWorkout {
        id: WorkoutId,
        /// The Routine that it follows, as the owner saw it. Another device may have changed or
        /// deleted it since.
        routine: Option<Routine>,
    },
    /// Says what was tracked so far in one, which may have ended since. It names all of it and when
    /// each set was done, so that it can be repeated and be late, and what got lost is made good
    /// by the next.
    SaveWorkout(RunningWorkout),
    /// The check-in for `day`, on which it started.
    FinishWorkout {
        id: WorkoutId,
        day: Date,
    },
    /// Leaves nothing of one that runs. The app sends what [`RunningWorkout::discard`] says.
    DiscardWorkout {
        id: WorkoutId,
        /// When something was last tracked in it, as far as the phone knows, whose clock can be
        /// ahead.
        last_change: Timestamp,
    },
    /// Says what one day is, and nothing about the same day of other weeks. It names the
    /// wanted kind instead of switching it, so that a repeated request changes nothing.
    SetDay {
        day: Date,
        kind: DayKind,
    },
    /// Says when the owner will move today, or that they won't. It replaces any answer
    /// from before.
    Answer(Answer),
    /// Takes back today's skip. After "not today", the day has no answer again.
    TakeBackSkip,
    /// Says that now isn't the moment. It isn't a skip: the nudges that are still to come
    /// wait for half an hour, and then it is time.
    Later,
    /// Says how the owner ate today. It does nothing if `day` is over, and it is no check-in for
    /// Movement.
    AnswerMeals {
        day: Date,
        answer: MealAnswer,
    },
    /// Goes on Vacation until `back`, which is the first day after it, or changes that day while
    /// one runs. It changes nothing if `back` isn't one of [`Screen::days_back`].
    GoOnVacation {
        back: Date,
    },
    /// Says that the owner is back early.
    EndVacation,
    /// Adds a note, or changes the one with the same id if it still has the text that the
    /// draft started from. If not, it changes nothing.
    WriteFuel(FuelDraft),
    /// It can be brought back for at least 24 hours.
    DeleteFuel(FuelId),
    RestoreFuel(FuelId),
    /// Adds one more bottle of water. It names the day, which must still be today, and how many
    /// that makes, so that a repeated request adds no other.
    AddBottle {
        day: Date,
        makes: u8,
    },
    /// Takes the last one back, which leaves so many.
    UndoBottle {
        day: Date,
        leaves: u8,
    },
    /// Changes one of the settings from now on. It changes nothing if there is a
    /// [`Settings::conflict`].
    Set(Setting),
    /// Adds a Routine to the Workout Plan, or changes one that is still as it was before. It
    /// changes nothing if that would leave it without exercises or without a name.
    WriteRoutine(RoutineChange),
    /// Deletes a Routine for good, as long as it is still like this one.
    DeleteRoutine(Routine),
    /// Adds an exercise of the owner's own to the list, under the name that they typed. It changes
    /// nothing if one is called that already, but for accents, capitals and spaces.
    CreateExercise(String),
    /// Answers [`Proposal::WorkoutPlan`], whether or not the owner wants to make one now: it only
    /// ends it.
    AnswerPlanProposal,
    /// Goes to that step of the welcome, onward or back. It changes nothing once that is over.
    Welcome(WelcomeStep),
    /// Ends the welcome for good.
    EndWelcome,
    /// Ends the Tour for good, whether the owner saw all of it or not.
    EndTour,
}

/// Tells one push subscription of a phone from the next. It is made from the subscription,
/// which stays in the backend, and gives nothing of it away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionFingerprint(pub u64);

/// Something the rules react to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Owner(Action),
    /// The owner opened the app, or came back to it. Loading by itself doesn't count, and
    /// neither does anything else that an app nobody looks at can do.
    AppOpened,
    /// The wake time asked for in [`Outcome::next_wake`] came. It can arrive late or twice.
    AlarmFired,
    /// The phone gave its subscription, which gets the pushes from now on. This happens
    /// each time the app opens or loads by itself, mostly with the same one.
    PhoneSaved(SubscriptionFingerprint),
    /// The push service took a push for the phone. Unlike the others, each one counts, so it must
    /// not be given twice.
    PushTaken,
    /// The push service said that nothing sent to this subscription can arrive any more.
    PhoneGone(SubscriptionFingerprint),
    /// The owner deleted their account, or their access was taken away. The state that follows is
    /// of no use any more.
    AccountDeleted,
}

impl Event {
    /// Whether the owner does something with the app.
    fn is_use(&self) -> bool {
        matches!(self, Self::Owner(_) | Self::AppOpened)
    }
}

/// Everything Mavie remembers. Callers store it as they get it and never look inside.
///
/// It outlives every version of this code, so what is stored must stay readable: a new field needs
/// a default, and a name that changes needs a step that moves what is stored (`AGENTS.md`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    welcome: Welcome,
    tour: Tour,
    /// The first day of which everything is known that a Lapse goes by.
    remembers_since: Option<Date>,
    /// The last day on which the owner used the app in any way, or that of the first event.
    last_used: Option<Date>,
    /// Only those that the owner made without the app. Finished Workouts count by themselves.
    check_ins: Vec<CheckIn>,
    workouts: Workouts,
    deleted_workouts: workout::Deleted,
    settings: Settings,
    home_weekdays_before: HomeWeekdaysBefore,
    days: Days,
    /// When an Office Day last became a Home Day on that day itself, by the phone's clock.
    home_since: Option<DateTime>,
    /// When the owner last took back "not today", by the phone's clock.
    skip_taken_back: Option<DateTime>,
    answers: Answers,
    last_tiny: Option<LastTiny>,
    later: Option<Later>,
    /// What a slot that the owner moved today left behind.
    set_aside: SetAside,
    /// Days that say nothing about how the owner does: a Lapse doesn't count them, and the Target
    /// Review leaves out their weeks. An action that is gone stored them, so there are no new ones.
    passed_over: BTreeSet<Date>,
    vacations: Vacations,
    morning_push: MorningPush,
    meals: Meals,
    meal_push: MealPush,
    nudges: Nudges,
    nudge_notes: NudgeNotes,
    comeback_notes: ComebackNotes,
    fuel: Notes,
    workout_plan: WorkoutPlan,
    own_exercises: OwnExercises,
    notes_of_days: NotesOfDays,
    bottles: Bottles,
    water_nudges: WaterNudges,
    wordings: Wordings,
    proposed: Option<Proposed>,
    absences: Absences,
    /// On how many days Mavie proposed to move on two days a week.
    days_proposing_two: u8,
    plan_proposal: PlanProposal,
    /// That of the newest check-in, also if it was undone since.
    last_celebration: Option<Celebration>,
    phone: Option<Phone>,
    usage: Usage,
}

/// The phone that gets the pushes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Phone {
    subscription: SubscriptionFingerprint,
    /// Whether the push service said that the subscription is gone.
    #[serde(default)]
    gone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct CheckIn {
    habit: Habit,
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
}

/// What the caller must do after an event: store the state, send the pushes,
/// replace any pending alarm with the next wake time, and write down the usage events.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub state: State,
    pub pushes: Vec<Push>,
    pub next_wake: Option<Timestamp>,
    /// For the Host, under the owner's random ID and nothing else (`docs/measuring.md`).
    pub usage: Vec<UsageEvent>,
}

/// Applies one event. `now` carries the owner's time zone.
///
/// Repeating an event is harmless: requests are retried and alarms can fire twice.
pub fn handle(mut state: State, now: &Zoned, event: Event) -> Outcome {
    let before = usage::Before::of(&state, now, &event);
    let (pushes, next_wake) = apply(&mut state, now, event);
    let usage = usage::take(&mut state, before, now);
    Outcome {
        state,
        pushes,
        next_wake,
        usage,
    }
}

/// Changes the state. Gives the pushes to send, and the next wake time.
fn apply(state: &mut State, now: &Zoned, event: Event) -> (Vec<Push>, Option<Timestamp>) {
    let mut pushes = Vec::new();
    welcome::arrive_anew(state);
    state.remembers_since.get_or_insert(day_of(now));
    state.last_used.get_or_insert(day_of(now));
    state.absences.remember_from(day_of(now));
    let is_use = event.is_use();
    if is_use {
        absence::note_use(state, now);
    }
    workout::end_forgotten(state, now);
    state.fuel.forget_deleted(now);
    state.notes_of_days.remember(now, &state.fuel);
    comeback::remember(state, now);
    let greeting = vacation::situation_that_greets(state, now);
    match event {
        Event::Owner(Action::CheckIn(habit)) => {
            check_in(state, habit, now);
        }
        Event::Owner(Action::UndoCheckIn(habit)) => {
            let day = day_of(now);
            let undone = CheckIn { habit, day };
            state.check_ins.retain(|check_in| *check_in != undone);
        }
        Event::Owner(Action::UndoWorkout(id)) => workout::undo(state, id, now),
        Event::Owner(Action::StartWorkout { id, routine }) => {
            workout::start(state, id, routine, now);
        }
        Event::Owner(Action::SaveWorkout(workout)) => workout::save(state, workout, now),
        Event::Owner(Action::FinishWorkout { id, day }) => {
            workout::finish(state, id, day, now);
        }
        Event::Owner(Action::DiscardWorkout { id, last_change }) => {
            workout::discard(state, id, last_change, now);
        }
        Event::Owner(Action::SetDay { day, kind }) => {
            days::set(state, day, kind, now);
        }
        Event::Owner(Action::Answer(answer)) => {
            question::answer(state, answer, now);
        }
        Event::Owner(Action::Later) => later::start(state, now),
        Event::Owner(Action::TakeBackSkip) => skip::take_back(state, now),
        Event::Owner(Action::AnswerMeals { day, answer }) => state.meals.set(day, answer, now),
        Event::Owner(Action::GoOnVacation { back }) => vacation::go(state, back, now),
        Event::Owner(Action::EndVacation) => vacation::end(state, now),
        Event::Owner(Action::WriteFuel(draft)) => state.fuel.write(draft, now),
        Event::Owner(Action::DeleteFuel(id)) => state.fuel.delete(id, now),
        Event::Owner(Action::RestoreFuel(id)) => state.fuel.restore(id),
        Event::Owner(
            Action::AddBottle { day, makes: count } | Action::UndoBottle { day, leaves: count },
        ) => state.bottles.set(day, count, now),
        Event::Owner(Action::Set(setting)) => settings::change(state, setting, now),
        Event::Owner(Action::WriteRoutine(change)) => state.workout_plan.write(change),
        Event::Owner(Action::DeleteRoutine(routine)) => state.workout_plan.delete(&routine),
        Event::Owner(Action::CreateExercise(name)) => state.own_exercises.create(&name),
        Event::Owner(Action::AnswerPlanProposal) => state.plan_proposal = PlanProposal::Over,
        Event::Owner(Action::Welcome(step)) => state.welcome.go_to(step),
        Event::Owner(Action::EndWelcome) => state.welcome.end(now),
        Event::Owner(Action::EndTour) => state.tour.end(now),
        // Counted above, or only in `usage.rs`.
        Event::AppOpened | Event::PushTaken | Event::AccountDeleted => {}
        Event::AlarmFired => {
            pushes.extend(morning_push::take_due(state, now));
            pushes.extend(nudges::take_due(state, now));
            // After those for Movement, which both stay away from.
            pushes.extend(water_nudges::take_due(state, now));
            pushes.extend(meal_push::take_due(state, now));
            for push in &mut pushes {
                let about = wordings::about(state, push.message, day_of(now));
                state.wordings.take_next(push, about.as_ref());
            }
        }
        Event::PhoneSaved(subscription) => {
            // Only a new subscription can work again after the old one is gone.
            if state.phone.map(|phone| phone.subscription) != Some(subscription) {
                state.phone = Some(Phone {
                    subscription,
                    gone: false,
                });
            }
        }
        Event::PhoneGone(subscription) => {
            // The answer can be late, and the phone may have a new subscription by then.
            let current = state.phone.get_or_insert(Phone {
                subscription,
                gone: true,
            });
            if current.subscription == subscription {
                current.gone = true;
            }
        }
    }
    if state.welcome.step().is_some() {
        // Nothing is planned or proposed yet. The event that ends it does that.
        return (pushes, None);
    }
    morning_push::plan(state, now);
    nudges::plan(state, now);
    meal_push::plan(state, now);
    water_nudges::plan(state, now);
    vacation::end_greeting(state, greeting, now);
    if is_use {
        proposal::make(state, now);
    }
    let wakes = [
        state.morning_push.next_wake(),
        state.nudges.next_wake(),
        state.meal_push.next_wake(),
        state.water_nudges.next_wake(),
        state.workouts.next_wake(),
    ];
    (pushes, wakes.into_iter().flatten().min())
}

/// Changes nothing about a day that counts already.
fn check_in(state: &mut State, habit: Habit, now: &Zoned) {
    let day = day_of(now);
    later::end(state, now);
    if !has_moved(state, day) {
        state.check_ins.push(CheckIn { habit, day });
        celebrate(state, now);
    }
}

/// For the first thing that the owner did to make a day count.
fn celebrate(state: &mut State, now: &Zoned) {
    let celebration = Celebration::draw(now, state.last_celebration);
    state.last_celebration = Some(celebration);
}

/// Whether that day has a check-in for Movement.
fn has_moved(state: &State, day: Date) -> bool {
    !counted::on(state, day).is_empty()
}

/// Whether the app still asks for Movement on that day: it is a Home Day on which the owner
/// neither moved nor skipped, and neither in a Vacation nor in an Absence.
fn wants_movement(state: &State, day: Date) -> bool {
    days::kind(state, day) == DayKind::Home
        && !has_moved(state, day)
        && state.answers.on(day) != Some(Answer::Skip)
        && !vacation::is_on_vacation(state, day)
        && !absence::is_absent(state, day)
}

/// The slot that `today` goes by without an answer.
fn unanswered_slot(state: &State, today: Date) -> Option<MovementSlot> {
    let reasons = [
        state.home_since,
        state.skip_taken_back,
        vacation::ended_at(state),
        state.welcome.ended_at(),
    ];
    let of_today = reasons
        .into_iter()
        .flatten()
        .filter(|at| day_at(*at) == today);
    let slot_times = &state.settings.slot_times;
    state
        .answers
        .unanswered_slot(today, of_today.max(), slot_times)
}

/// In the week of `day`, from Monday to Sunday, by the days the check-ins count for.
fn days_moved(state: &State, day: Date) -> usize {
    let monday = day.saturating_sub(i64::from(day.weekday().to_monday_zero_offset()).days());
    let week = (0..7_i64).map(|after| monday.saturating_add(after.days()));
    week.filter(|day| has_moved(state, *day)).count()
}
