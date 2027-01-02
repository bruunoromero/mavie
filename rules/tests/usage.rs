//! What the Host learns about how Mavie is used.

use crate::common::*;
use jiff::ToSpan;
use mavie_rules::{
    Action, Event, Habit, MealAnswer, Outcome, Setting, Situation, State, SubscriptionFingerprint,
    UsageEvent::{self, *},
    WelcomeStep,
};

const OPENED: Event = Event::AppOpened;
const PHONE: Event = Event::PhoneSaved(SubscriptionFingerprint(1));
const CHECK_IN: Action = Action::CheckIn(Habit::Movement);
const UNDO: Action = Action::UndoCheckIn(Habit::Movement);

/// Somebody who joined on Thursday, 2026-12-24, and is through the welcome.
fn owner() -> Mavie {
    let mut mavie = new_owner();
    mavie.owner("2026-12-24 07:00", Action::EndWelcome);
    mavie
}

fn measuring(on: bool) -> Action {
    Action::Set(Setting::MeasuresUse(on))
}

fn bottle(makes: u8) -> Action {
    let day = day("2026-12-24");
    Action::AddBottle { day, makes }
}

/// What comes of these, one after the other.
fn told(mavie: &mut Mavie, steps: &[(&str, Action)]) -> Vec<UsageEvent> {
    let steps = steps.iter();
    steps
        .flat_map(|(at, action)| mavie.owner(at, action.clone()).usage)
        .collect()
}

#[test]
fn nothing_is_told_before_the_first_screen_of_the_welcome_is_left() {
    let mut mavie = new_owner();
    for event in [OPENED, PHONE, Event::AlarmFired] {
        assert_eq!(mavie.event("2026-12-24 12:00", event).usage, []);
    }
    let on = Action::Welcome(WelcomeStep::MovementDays);
    let left = mavie.owner("2026-12-24 12:01", on.clone());
    // The phone allowed them before, which holds still.
    assert_eq!(left.usage, [Joined, PushesAllowed]);
    let again = [
        ("2026-12-24 12:01", on.clone()),
        ("2026-12-24 12:02", Action::Welcome(WelcomeStep::About)),
        ("2026-12-24 12:03", on),
    ];
    assert_eq!(told(&mut mavie, &again), []);
}

#[test]
fn whoever_goes_back_to_the_first_screen_is_measured_still() {
    let mut mavie = new_owner();
    for step in [WelcomeStep::MovementDays, WelcomeStep::About] {
        mavie.owner("2026-12-24 12:00", Action::Welcome(step));
    }
    assert_eq!(mavie.event("2026-12-24 12:01", OPENED).usage, [AppOpened]);
}

#[test]
fn whoever_refuses_on_the_first_screen_is_never_told_to_have_joined() {
    let mut mavie = new_owner();
    let steps = [
        ("2026-12-24 12:00", measuring(false)),
        ("2026-12-24 12:01", Action::Welcome(WelcomeStep::Pushes)),
        ("2026-12-24 12:02", Action::EndWelcome),
    ];
    assert_eq!(told(&mut mavie, &steps), []);
    for event in [OPENED, PHONE] {
        assert_eq!(mavie.event("2026-12-24 12:03", event).usage, []);
    }
    // From then on, only what happens next counts.
    assert_eq!(mavie.owner("2026-12-25 12:00", measuring(true)).usage, []);
    assert_eq!(mavie.event("2026-12-25 12:01", OPENED).usage, [AppOpened]);
}

#[test]
fn whoever_goes_before_that_was_never_measured() {
    let gone = new_owner().event("2026-12-24 12:00", Event::AccountDeleted);
    assert_eq!(gone.usage, []);
}

#[test]
fn the_end_of_the_welcome_is_told_once() {
    let mut mavie = new_owner();
    let steps = [
        ("2026-12-24 12:00", Action::Welcome(WelcomeStep::Pushes)),
        ("2026-12-24 12:01", Action::EndWelcome),
        ("2026-12-24 12:01", Action::EndWelcome),
    ];
    assert_eq!(told(&mut mavie, &steps), [Joined, WelcomeFinished]);
}

#[test]
fn pushes_are_allowed_once_whichever_phone_comes_later() {
    let mut mavie = owner();
    let another = SubscriptionFingerprint(2);
    let mut told = Vec::new();
    for event in [
        PHONE,
        PHONE,
        Event::PhoneGone(SubscriptionFingerprint(1)),
        Event::PhoneSaved(another),
    ] {
        told.extend(mavie.event("2026-12-24 12:00", event).usage);
    }
    assert_eq!(told, [PushesAllowed]);
}

#[test]
fn an_opening_is_told_once_a_day() {
    let mut mavie = owner();
    let mut opened = |at| mavie.event(at, OPENED).usage;
    assert_eq!(opened("2026-12-24 12:00"), [AppOpened]);
    assert_eq!(opened("2026-12-24 12:00"), []);
    // The day ends at 04:00.
    assert_eq!(opened("2026-12-25 03:59"), []);
    assert_eq!(opened("2026-12-25 04:00"), [AppOpened]);
}

#[test]
fn a_day_that_travelling_brings_back_is_told_once() {
    let mut mavie = owner();
    mavie.event("2026-12-24 12:00", OPENED);
    let first = mavie.now("2026-12-25 05:00");
    assert_eq!(mavie.event_at(&first, OPENED).usage, [AppOpened]);
    mavie.travel_to("America/Los_Angeles");
    let there = first.with_time_zone(mavie.zone().clone());
    assert_eq!(mavie.event_at(&there, OPENED).usage, []);
    assert_eq!(mavie.event("2026-12-25 12:00", OPENED).usage, []);
}

#[test]
fn a_push_is_told_once_the_push_service_took_it() {
    let mut mavie = owner();
    mavie.event("2026-12-24 07:30", PHONE);
    let opened = mavie.event("2026-12-24 08:00", OPENED);
    let wake = opened.next_wake.unwrap();
    let wake = wake.to_zoned(mavie.zone().clone());
    let due = mavie.event_at(&wake, Event::AlarmFired);
    assert_eq!((due.pushes.len(), due.usage), (1, vec![]));
    let taken = mavie.event_at(&wake, Event::PushTaken);
    assert_eq!((taken.pushes.len(), taken.usage), (0, vec![PushSent]));
    assert_eq!(taken.next_wake, due.next_wake);

    mavie.owner("2026-12-24 12:00", measuring(false));
    assert_eq!(mavie.event("2026-12-24 12:01", Event::PushTaken).usage, []);
}

#[test]
fn a_day_has_one_check_in_whatever_is_taken_back() {
    let mut mavie = owner();
    let steps = [
        ("2026-12-24 12:00", CHECK_IN),
        ("2026-12-24 12:00", CHECK_IN),
        ("2026-12-24 12:01", UNDO),
        ("2026-12-24 12:02", CHECK_IN),
        ("2026-12-24 12:03", UNDO),
        // Nor does a Workout in its place count twice.
        ("2026-12-24 13:00", start(1)),
        ("2026-12-24 13:30", finish(1, "2026-12-24")),
        ("2026-12-25 12:00", CHECK_IN),
    ];
    assert_eq!(told(&mut mavie, &steps), [CheckIn, CheckIn]);
}

#[test]
fn a_workout_is_a_check_in_once_it_is_finished_also_after_its_day() {
    let mut mavie = owner();
    assert_eq!(mavie.owner("2026-12-25 03:50", start(1)).usage, []);
    let finished = mavie.owner("2026-12-25 04:20", finish(1, "2026-12-24"));
    assert_eq!(finished.usage, [CheckIn]);
    let today = [
        ("2026-12-25 04:20", finish(1, "2026-12-24")),
        ("2026-12-25 12:00", CHECK_IN),
    ];
    assert_eq!(told(&mut mavie, &today), [CheckIn]);
}

#[test]
fn each_bottle_is_told_once_also_if_it_is_taken_back_and_added_again() {
    let mut mavie = owner();
    let undo = Action::UndoBottle {
        day: day("2026-12-24"),
        leaves: 0,
    };
    let steps = [
        ("2026-12-24 12:00", bottle(1)),
        ("2026-12-24 12:00", bottle(1)),
        ("2026-12-24 12:01", undo),
        ("2026-12-24 12:02", bottle(1)),
        ("2026-12-24 12:03", bottle(2)),
        // Late, on another day.
        ("2026-12-25 12:00", bottle(3)),
    ];
    assert_eq!(told(&mut mavie, &steps), [Bottle, Bottle]);
}

#[test]
fn an_answer_about_meals_is_told_once_and_not_which() {
    let mut mavie = owner();
    let steps = [
        ("2026-12-24 22:10", ate("2026-12-24", MealAnswer::No)),
        ("2026-12-24 22:10", ate("2026-12-24", MealAnswer::No)),
        ("2026-12-24 22:11", ate("2026-12-24", MealAnswer::Yes)),
    ];
    assert_eq!(told(&mut mavie, &steps), [MealsAnswered]);
}

#[test]
fn a_comeback_is_told_on_the_days_on_which_the_owner_sees_it() {
    let mut mavie = owner();
    // A Lapse begins after three Movement Days, whichever those are.
    let first = (28..36)
        .map(|day| format!("{} 12:00", self::day("2026-12-01") + (day - 1).days()))
        .find(|at| mavie.situation(at) == Situation::Comeback)
        .unwrap();
    let alarm = mavie.event(&first, Event::AlarmFired);
    assert!(!alarm.usage.contains(&ComebackShown));
    assert_eq!(
        mavie.event(&first, OPENED).usage,
        [AppOpened, ComebackShown]
    );
    assert_eq!(mavie.event(&first, OPENED).usage, []);
    assert_eq!(mavie.owner(&first, CHECK_IN).usage, [CheckIn]);
    // It stands there again.
    assert_eq!(mavie.owner(&first, UNDO).usage, []);
}

#[test]
fn a_vacation_is_told_when_it_begins_and_not_again_that_day() {
    let mut mavie = owner();
    let steps = [
        ("2026-12-24 12:00", go_until("2026-12-28")),
        ("2026-12-24 12:00", go_until("2026-12-28")),
        ("2026-12-24 12:01", go_until("2026-12-30")),
        ("2026-12-24 12:02", Action::EndVacation),
        ("2026-12-24 12:03", go_until("2026-12-27")),
        ("2026-12-26 12:03", go_until("2026-12-28")),
        ("2026-12-26 12:04", Action::EndVacation),
    ];
    assert_eq!(told(&mut mavie, &steps), [VacationStarted]);
    let another = mavie.owner("2026-12-27 12:00", go_until("2026-12-30"));
    assert_eq!(another.usage, [VacationStarted]);
}

#[test]
fn the_switch_stops_all_of_it_and_nothing_of_that_time_follows() {
    let mut mavie = owner();
    let steps = [
        ("2026-12-24 12:00", measuring(false)),
        ("2026-12-24 12:01", CHECK_IN),
        ("2026-12-24 12:02", bottle(1)),
        ("2026-12-24 12:03", go_until("2026-12-28")),
    ];
    assert_eq!(told(&mut mavie, &steps), []);
    for event in [OPENED, PHONE] {
        assert_eq!(mavie.event("2026-12-24 12:04", event).usage, []);
    }
    let gone = mavie
        .clone()
        .event("2026-12-24 12:05", Event::AccountDeleted);
    assert_eq!(gone.usage, []);

    let on = mavie.owner("2026-12-24 12:05", measuring(true));
    assert_eq!(on.usage, []);
    assert_eq!(mavie.event("2026-12-24 12:06", OPENED).usage, []);
    assert_eq!(mavie.owner("2026-12-24 12:07", bottle(2)).usage, [Bottle]);
}

#[test]
fn a_deleted_account_is_told_last() {
    let gone = owner().event("2026-12-26 12:00", Event::AccountDeleted);
    assert_eq!(gone.usage, [AccountDeleted]);
}

/// Nothing is written if the state stays the same (`opened` in the backend), so whatever is told
/// must have changed it.
#[test]
fn whatever_is_told_changes_what_is_stored() {
    let mut mavie = new_owner();
    let mut before = serde_json::to_string(&State::of_new_owner()).unwrap();
    mavie.owner("2026-12-24 07:00", Action::EndWelcome);
    let first = mavie.now("2026-12-24 08:00");
    for hour in 0..24 * 14 {
        let Outcome { state, usage, .. } = mavie.event_at(&(&first + hour.hours()), OPENED);
        let after = serde_json::to_string(&state).unwrap();
        assert!(usage.is_empty() || after != before);
        before = after;
    }
}
