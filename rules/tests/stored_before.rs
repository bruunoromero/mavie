//! States that the version before the one that knows weekdays really stored, made by its own code.
//! `docs/stored.md` says when they can go.

use crate::common;

use common::{Mavie, clock, day, finish, is_about_another_habit};
use mavie_rules::{
    Action::{ConfirmWeek, EndWelcome, Welcome},
    Clash,
    Event::{AlarmFired, AppOpened},
    Message, Proposal, Setting,
    Situation::{self, AskWeek, Night, Planned},
    Weekday,
    WelcomeStep::{self, About, MovementDays, SilentHours},
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Each with the time at which it was stored.
fn stored() -> BTreeMap<String, (String, Mavie)> {
    let all: BTreeMap<String, Value> =
        serde_json::from_str(include_str!("stored_before.json")).unwrap();
    let all = all.into_iter().map(|(name, it)| {
        let at = it["at"].as_str().unwrap().to_owned();
        (name, (at, Mavie::stored(&it["state"].to_string())))
    });
    all.collect()
}

fn of(name: &str) -> (String, Mavie) {
    stored().remove(name).unwrap()
}

/// Those of owners who lived with Mavie since the 7th.
const LIVED: [&str; 6] = [
    "asked",
    "later",
    "moving",
    "on_vacation",
    "planned",
    "skipped",
];

#[test]
fn whatever_the_day_was_it_loads_with_all_else_and_asks_for_the_week() {
    for name in LIVED {
        let (at, mavie) = of(name);
        let (screen, now) = (mavie.screen(&at), mavie.now(&at));

        let notes: Vec<_> = screen.fuel.iter().map(|it| it.text.as_str()).collect();
        assert_eq!(notes.len(), 2, "{name}");
        assert!(notes.contains(&"Subir a serra"), "{name}");
        let settings = &screen.settings;
        assert_eq!(settings.water_target, 3, "{name}");
        assert!(settings.note_in_every_nudge, "{name}");
        // A Workout on the 8th, two check-ins in the week of the 14th, and a Vacation before it.
        for (day, in_bloom) in [("2026-12-11", 2), ("2026-12-19", 2), ("2026-12-21", 0)] {
            let flowers = mavie.screen(&format!("{day} 21:30")).flowers();
            let bloom = flowers.into_iter().filter(|blooms| *blooms);
            assert_eq!(bloom.count(), in_bloom, "{name} on {day}");
        }

        assert!(screen.asks_for_week, "{name}");
        let expected = match name {
            "moving" => Situation::Workout,
            "on_vacation" => Situation::Vacation(day("2026-12-30")),
            _ => AskWeek,
        };
        assert_eq!(screen.situation(&now), expected, "{name}");
    }
}

#[test]
fn nothing_about_moving_is_sent_until_the_answer_and_water_and_meals_still_are() {
    for name in ["asked", "later", "planned", "skipped", "two_days_proposed"] {
        let (at, mut mavie) = of(name);
        let opened = mavie.event(&at, AppOpened);
        assert!(opened.pushes.is_empty(), "{name}");
        // An alarm that the version before set comes all the same.
        let alarm = mavie.event(&at, AlarmFired);
        let until = mavie.now(&at) + jiff::ToSpan::days(7);
        let until = until.strftime("%Y-%m-%d %H:%M").to_string();
        let sent = mavie.alarms_until(&until, alarm.next_wake);
        assert!(sent.len() > 20, "{name}: {sent:?}");
        for (at, push) in alarm
            .pushes
            .iter()
            .map(|it| (&at, it))
            .chain(sent.iter().map(|(at, it)| (at, it)))
        {
            assert!(is_about_another_habit(push), "{name} at {at}: {push:?}");
        }
    }
}

#[test]
fn the_answer_is_lived_by_at_once() {
    for name in ["asked", "later", "planned", "skipped"] {
        let (at, mut mavie) = of(name);
        let answered = mavie.owner(&at, ConfirmWeek);
        // A Friday. Neither the Later, the skip nor the days without a check-in matter now.
        assert_eq!(mavie.situation(&at), Planned(clock("18:00")), "{name}");
        let nudges = mavie.nudges_of("2026-12-25", answered);
        let times: Vec<_> = nudges.iter().map(|(at, _)| at.as_str()).collect();
        assert_eq!(times, ["17:45", "17:55", "18:05", "18:15"], "{name}");
        assert_eq!(nudges[0].1, Message::NudgeFirst);
        // What they had said about single days is gone, too.
        let screen = mavie.screen(&at);
        let mut coming = screen.coming_days().iter();
        assert!(coming.all(|it| !it.is_different()), "{name}");
    }
}

#[test]
fn a_running_workout_can_be_finished() {
    let (_, mut mavie) = of("moving");
    mavie.owner("2026-12-25 10:30", finish(7, "2026-12-25"));
    assert!(mavie.screen("2026-12-25 10:30").checked_in);
}

#[test]
fn a_vacation_goes_on_and_then_mavie_asks() {
    let (_, mavie) = of("on_vacation");
    assert_eq!(
        mavie.situation("2026-12-29 12:00"),
        Situation::Vacation(day("2026-12-30"))
    );
    assert_eq!(mavie.situation("2026-12-30 12:00"), AskWeek);
    assert_eq!(mavie.situation("2026-12-30 23:00"), Night);
}

#[test]
fn a_standing_proposal_of_two_days_is_gone() {
    let (at, mut mavie) = of("two_days_proposed");
    let now = mavie.now(&at);
    assert_eq!(mavie.screen(&at).proposal(&now), None);
    mavie.owner(&at, ConfirmWeek);
    // That of a plan takes its place.
    let screen = mavie.screen(&at);
    assert_eq!(screen.proposal(&now), Some(Proposal::WorkoutPlan));
}

#[test]
fn a_suggestion_that_their_silence_leaves_out_moves_to_the_nearest_that_works() {
    let (at, mut mavie) = of("silent_early");
    let settings = mavie.screen(&at).settings;
    assert_eq!(settings.silence.from, clock("17:30"));
    let suggested = settings.week.time(Weekday::Friday).unwrap();
    assert!(
        suggested < clock("17:30") && suggested > clock("12:00"),
        "{suggested}"
    );
    // Nothing else is in conflict with it.
    let now = mavie.now(&at);
    let screen = mavie.screen(&at);
    assert_eq!(screen.conflict(Setting::MeasuresUse(false), &now), None);
    let late = Setting::Weekday {
        weekday: Weekday::Friday,
        at: Some(clock("18:00")),
    };
    assert_eq!(
        screen.conflict(late, &now).unwrap().clash,
        Clash::SilentAgain
    );
    mavie.owner(&at, ConfirmWeek);
    assert!(!mavie.screen(&at).asks_for_week);
}

#[test]
fn a_welcome_goes_on_where_it_asks_for_the_days() {
    for (name, (at, mut mavie)) in stored() {
        let Some(step) = name.strip_prefix("welcome_") else {
            continue;
        };
        let expected = if step == "about" { About } else { MovementDays };
        let screen = mavie.screen(&at);
        assert_eq!(screen.welcome, Some(expected), "{name}");
        assert_eq!(screen.settings.water_target, 4, "{name}");
        mavie.owner(&at, Welcome(WelcomeStep::SilentHours));
        assert_eq!(mavie.screen(&at).welcome, Some(SilentHours), "{name}");
        mavie.owner(&at, EndWelcome);
        assert!(!mavie.screen(&at).asks_for_week, "{name}");
        assert_eq!(mavie.situation(&at), Planned(clock("18:00")), "{name}");
    }
}

#[test]
fn what_an_event_stored_loads_as_it_is() {
    for (name, (at, mut mavie)) in stored() {
        let stored = serde_json::to_string(&mavie.event(&at, AppOpened).state).unwrap();
        let again = Mavie::stored(&stored);
        assert_eq!(again.screen(&at), mavie.screen(&at), "{name}");
    }
}
