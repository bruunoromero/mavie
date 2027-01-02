//! What a new owner goes through before anything else.

use crate::common::*;
use mavie_rules::{
    Action, Event, Message, Setting, Situation, SubscriptionFingerprint,
    Weekday::{Friday, Monday, Wednesday},
    WelcomeStep,
};

const OPENED: Event = Event::AppOpened;

#[test]
fn it_asks_one_thing_after_the_other_and_can_go_back() {
    let mut mavie = new_owner();
    let mut asked = Vec::new();
    // Also at night, and on a day off.
    while let Situation::Welcome(step) = mavie.situation("2026-12-24 23:30") {
        asked.push(step);
        let on = step.next().map_or(Action::EndWelcome, Action::Welcome);
        mavie.owner("2026-12-24 23:30", on.clone());
        // Repeating it changes nothing.
        mavie.owner("2026-12-24 23:30", on);
    }
    use WelcomeStep::{About, Bottle, MovementDays, Pushes, SilentHours};
    let all = [About, MovementDays, SilentHours, Bottle, Pushes];
    assert_eq!(asked, all);
    assert_eq!(mavie.situation("2026-12-24 23:30"), Situation::Night);

    let before = all.map(WelcomeStep::before);
    assert_eq!(before[0], None);
    assert_eq!(
        before[1..],
        all[..4].iter().copied().map(Some).collect::<Vec<_>>()
    );
}

#[test]
fn a_reload_goes_on_at_the_same_question_with_all_that_was_said() {
    let mut mavie = new_owner();
    let until = Setting::SilentUntil(clock("06:30"));
    mavie.owner(
        "2026-12-25 12:00",
        Action::Welcome(WelcomeStep::SilentHours),
    );
    mavie.owner("2026-12-25 12:01", Action::Set(until));
    mavie.event("2026-12-27 12:00", OPENED);
    let screen = mavie.screen("2026-12-27 12:00");
    assert_eq!(screen.welcome, Some(WelcomeStep::SilentHours));
    assert_eq!(screen.settings.silence.until, clock("06:30"));
}

#[test]
fn what_it_suggests_goes_together() {
    let mavie = new_owner();
    let (screen, now) = (
        mavie.screen("2026-12-25 12:00"),
        mavie.now("2026-12-25 12:00"),
    );
    // Anything that clashes would show whatever is set.
    assert_eq!(screen.conflict(Setting::MeasuresUse(false), &now), None);
    let week = screen.settings.week;
    for (day, at) in [(Monday, "18:00"), (Wednesday, "18:00"), (Friday, "18:00")] {
        assert_eq!(week.time(day), Some(clock(at)));
    }
    assert_eq!(screen.settings.movement_target(), 3);
}

#[test]
fn a_setting_that_conflicts_is_refused_there_too() {
    let mut mavie = new_owner();
    mavie.owner(
        "2026-12-25 12:00",
        Action::Set(weekday(Friday, Some("03:00"))),
    );
    let settings = mavie.screen("2026-12-25 12:00").settings;
    assert_eq!(settings.week.time(Friday), Some(clock("18:00")));
}

#[test]
fn what_is_stored_from_before_is_through_it() {
    let mavie = Mavie::stored("{}");
    assert_eq!(mavie.screen("2026-12-25 12:00").welcome, None);
}

#[test]
fn nothing_brings_it_back() {
    let mut mavie = new_owner();
    mavie.owner("2026-12-25 12:00", Action::EndWelcome);
    mavie.owner(
        "2026-12-25 12:00",
        Action::Welcome(WelcomeStep::MovementDays),
    );
    assert_eq!(mavie.screen("2026-12-25 12:00").welcome, None);
}

#[test]
fn an_answer_that_was_lost_is_noticed() {
    let mut mavie = new_owner();
    let now = mavie.now("2026-12-25 12:00");
    let on = Action::Welcome(WelcomeStep::MovementDays);
    assert!(mavie.screen_at(&now).lacks(&on, &now));
    assert!(mavie.screen_at(&now).lacks(&Action::EndWelcome, &now));
    mavie.event_at(&now, Event::Owner(on.clone()));
    assert!(!mavie.screen_at(&now).lacks(&on, &now));
    mavie.event_at(&now, Event::Owner(Action::EndWelcome));
    // Another device was faster.
    for action in [on, Action::EndWelcome] {
        assert!(!mavie.screen_at(&now).lacks(&action, &now));
    }
}

#[test]
fn only_the_last_step_speaks_of_pushes_and_nothing_else_is_asked() {
    let mut mavie = new_owner();
    // Late enough for the question about meals, and with what makes Mavie propose a plan.
    for (step, speaks) in [(WelcomeStep::About, false), (WelcomeStep::Pushes, true)] {
        mavie.owner("2026-12-25 22:30", Action::Welcome(step));
        let now = mavie.now("2026-12-25 22:30");
        let screen = mavie.screen_at(&now);
        assert_eq!(screen.speaks_of_pushes(), speaks);
        assert_eq!(screen.meals(&now), None);
        assert_eq!(screen.proposal(&now), None);
        // Mavie is up, or they couldn't ask for pushes.
        assert_eq!(screen.mood(&now), mavie_rules::Mood::Ready);
    }
    mavie.owner("2026-12-25 22:30", Action::EndWelcome);
    mavie.owner("2026-12-25 22:30", Action::EndTour);
    assert!(mavie.screen("2026-12-25 22:30").speaks_of_pushes());
}

#[test]
fn whoever_stops_halfway_gets_nothing_however_long_it_takes() {
    let mut mavie = new_owner();
    let first = mavie.now("2026-12-21 08:00");
    let quarters =
        (0..24 * 4 * 40).map(|quarter| &first + jiff::SignedDuration::from_mins(15 * quarter));
    for (number, now) in quarters.enumerate() {
        let event = match number % 97 {
            3 => OPENED,
            5 => Event::PhoneSaved(SubscriptionFingerprint(1)),
            7 => Event::Owner(Action::Welcome(WelcomeStep::MovementDays)),
            _ => Event::AlarmFired,
        };
        let outcome = mavie.event_at(&now, event);
        assert_eq!(outcome.pushes, [], "{now}");
        assert_eq!(outcome.next_wake, None, "{now}");
    }
}

/// What is sent in the four weeks after an event of that moment.
fn sent_after(mavie: &mut Mavie, at: &str, event: Event) -> Vec<(String, Message)> {
    let outcome = mavie.event(at, event);
    assert_eq!(outcome.pushes, []);
    let sent = mavie.alarms_until("2027-01-29 12:00", outcome.next_wake);
    sent.into_iter()
        .map(|(at, push)| (at, push.message))
        .collect()
}

#[test]
fn an_owner_who_took_weeks_is_like_one_who_just_arrived() {
    // Before the time of a Movement Day, whatever else is over by then.
    for end in [
        "2027-01-01 08:00",
        "2027-01-01 10:30",
        "2027-01-01 14:00",
        "2027-01-01 17:00",
    ] {
        let mut slow = new_owner();
        for day in ["2026-11-02", "2026-11-03", "2026-11-20", "2026-12-10"] {
            slow.event(&format!("{day} 12:00"), OPENED);
        }
        let mut new = new_owner();
        let after_weeks = sent_after(&mut slow, end, Event::Owner(Action::EndWelcome));
        let at_once = sent_after(&mut new, end, Event::Owner(Action::EndWelcome));
        assert_eq!(after_weeks, at_once, "{end}");
        assert!(!after_weeks.iter().any(|(at, _)| at.as_str() < end));
        // Neither a Lapse nor an Absence begins sooner.
        let is_early = |(at, message): &(String, Message)| {
            matches!(message, Message::Comeback | Message::Weekly) && at.as_str() < "2027-01-04"
        };
        assert!(!after_weeks.iter().any(is_early));
    }
}

#[test]
fn a_time_that_is_past_when_it_ends_brings_no_push() {
    let ended = |at: &str| {
        let mut mavie = new_owner();
        mavie.owner("2026-12-25 17:00", Action::Welcome(WelcomeStep::Pushes));
        let outcome = mavie.owner(at, Action::EndWelcome);
        mavie.nudges_of("2026-12-25", outcome)
    };
    assert_eq!(ended("2026-12-25 18:00"), []);
    assert_eq!(ended("2026-12-25 18:20"), []);
    // It is still ahead.
    assert!(!ended("2026-12-25 17:50").is_empty());
}
