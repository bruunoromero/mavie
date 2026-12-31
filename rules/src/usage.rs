//! What the Host learns about how Mavie is used: that something happened, and never what it was
//! about (`docs/measuring.md`).

use crate::{
    Event, Push, Situation, State, WelcomeStep, by_day::ByDay, counted, day_of, screen, vacation,
};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, iter::repeat_n, mem::replace};

/// Something that happened, once. None of them ever gets a value: whatever the owner wrote, set or
/// answered could slip in there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageEvent {
    /// A new owner left the first screen of the welcome, which says that this is measured.
    Joined,
    WelcomeFinished,
    /// For the first time ever, on any phone.
    PushesAllowed,
    /// Once a day.
    AppOpened,
    /// Mavie had a push for a phone that gets them. Nobody knows whether it arrived.
    PushSent,
    AccountDeleted,
    /// A day counts now, by a Workout too. Once for each day.
    CheckIn,
    Bottle,
    /// Once a day.
    MealsAnswered,
    /// The owner used the app while a Comeback stood on the home. Once a day.
    ComebackShown,
    VacationStarted,
}

impl UsageEvent {
    /// What the Host's queries ask for, so it never changes (`docs/setup.md`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Joined => "joined",
            Self::WelcomeFinished => "welcome_finished",
            Self::PushesAllowed => "pushes_allowed",
            Self::AppOpened => "app_opened",
            Self::PushSent => "push_sent",
            Self::AccountDeleted => "account_deleted",
            Self::CheckIn => "check_in",
            Self::Bottle => "bottle",
            Self::MealsAnswered => "meals_answered",
            Self::ComebackShown => "comeback_shown",
            Self::VacationStarted => "vacation_started",
        }
    }
}

/// What was told already, so that nothing is told twice. It is kept while the owner has it switched
/// off too, or all of that time would follow once it is on again.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Usage {
    joined: bool,
    pushes_allowed: bool,
    opened: Option<Date>,
    comeback: Option<Date>,
    vacation: Option<Date>,
    /// The most that there were.
    bottles: ByDay<u8>,
    /// Days that counted once and no longer do.
    taken_back: BTreeSet<Date>,
}

/// What an event changes can only be told by what was there before it.
pub(crate) struct Before {
    is_welcoming: bool,
    has_answered_meals: bool,
    counted: BTreeSet<Date>,
    is_opening: bool,
    is_use: bool,
    is_deletion: bool,
}

impl Before {
    pub(crate) fn of(state: &State, now: &Zoned, event: &Event) -> Self {
        Self {
            is_welcoming: state.welcome.step().is_some(),
            has_answered_meals: state.meals.on(day_of(now)).is_some(),
            counted: counted::days(state),
            is_opening: matches!(event, Event::AppOpened),
            is_use: matches!(event, Event::Owner(_) | Event::AppOpened),
            is_deletion: matches!(event, Event::AccountDeleted),
        }
    }
}

/// What is to be told after an event that led to this state and these pushes.
pub(crate) fn take(
    state: &mut State,
    pushes: &[Push],
    before: Before,
    now: &Zoned,
) -> Vec<UsageEvent> {
    let step = state.welcome.step();
    if !state.usage.joined && step == Some(WelcomeStep::About) {
        return Vec::new();
    }
    let today = day_of(now);
    let counted = counted::days(state);
    let shows_comeback = before.is_use && screen(state, now).situation(now) == Situation::Comeback;
    let begins_vacation = vacation::last_begin(state) == Some(today);
    let has_phone = state.phone.is_some_and(|phone| !phone.gone);
    let bottles = state.bottles.on(today);
    let has_answered_meals = state.meals.on(today).is_some();

    let usage = &mut state.usage;
    let more_bottles = bottles.saturating_sub(usage.bottles.on(today).unwrap_or_default());
    if more_bottles > 0 {
        usage.bottles.set(today, bottles, now);
    }
    let taken_back = before.counted.difference(&counted);
    usage.taken_back.extend(taken_back);
    let new_days = counted.difference(&before.counted);
    let new_days = new_days.filter(|day| !usage.taken_back.contains(day));

    use UsageEvent::*;
    let once = |happened: bool| usize::from(happened);
    let times = [
        (Joined, once(!replace(&mut usage.joined, true))),
        (WelcomeFinished, once(before.is_welcoming && step.is_none())),
        (
            PushesAllowed,
            once(has_phone && !replace(&mut usage.pushes_allowed, true)),
        ),
        (
            AppOpened,
            once(before.is_opening && is_first(&mut usage.opened, today)),
        ),
        (
            ComebackShown,
            once(shows_comeback && is_first(&mut usage.comeback, today)),
        ),
        (CheckIn, new_days.count()),
        (Bottle, usize::from(more_bottles)),
        (
            MealsAnswered,
            once(has_answered_meals && !before.has_answered_meals),
        ),
        (
            VacationStarted,
            once(begins_vacation && is_first(&mut usage.vacation, today)),
        ),
        (PushSent, if has_phone { pushes.len() } else { 0 }),
        (AccountDeleted, once(before.is_deletion)),
    ];
    if !state.settings.measures_use {
        return Vec::new();
    }
    let events = times.into_iter();
    events
        .flat_map(|(event, times)| repeat_n(event, times))
        .collect()
}

/// Whether nothing was told on `today`, which travelling can make an earlier day again.
fn is_first(told: &mut Option<Date>, today: Date) -> bool {
    let is_first = *told < Some(today);
    *told = (*told).max(Some(today));
    is_first
}
