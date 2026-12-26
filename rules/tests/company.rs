//! On the way, Mavie names something to enjoy along it: another one each day, and only what fits
//! the places where the owner moves.

mod common;

use common::{Mavie, all_choices, moving_at, pick, set_day};
use jiff::ToSpan;
use mavie_rules::{
    Action::{CheckIn, InMeeting, Rest, SetOff, ShrinkTo, UndoCheckIn},
    Company::{self, Audiobook, CheerfulMusic, Episode, FunnyPodcast, OldMusic, Podcast},
    DayKind,
    Habit::Movement,
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    MovementSlot::Lunch,
    Screen,
    Situation::OnTheWay,
    TinyVersion,
};
use std::collections::BTreeSet;

// The 25th of December is a Friday, and so a Home Day.

fn company(mavie: &Mavie, at: &str) -> Option<Company> {
    mavie.screen(at).company(&mavie.now(at))
}

/// At noon on so many days in a row from the 25th on. The owner sets off on each.
fn on_the_way(mavie: &mut Mavie, days: i64) -> Vec<Company> {
    let first = mavie.now("2026-12-25 12:00");
    let days = (0..days).map(|day| {
        let at = first.saturating_add(day.days());
        let at = at.strftime("%Y-%m-%d %H:%M").to_string();
        mavie.owner(&at, set_day(&at[..10], DayKind::Home));
        mavie.owner(&at, SetOff);
        company(mavie, &at).expect("one on every way")
    });
    days.collect()
}

#[test]
fn it_is_only_named_on_the_way() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    // Planned, and getting up.
    for at in ["2026-12-25 09:00", "2026-12-25 12:50"] {
        assert_eq!(company(&mavie, at), None, "{at}");
    }
    let at = "2026-12-25 12:51";
    mavie.owner(at, SetOff);
    assert!(company(&mavie, at).is_some());

    let others = [InMeeting, Rest, CheckIn(Movement)];
    for action in others.into_iter().chain(TinyVersion::ALL.map(ShrinkTo)) {
        let mut mavie = mavie.clone();
        mavie.owner(at, action.clone());
        assert_eq!(company(&mavie, at), None, "{action:?}");
    }
}

#[test]
fn it_stays_the_same_all_day_and_on_every_device() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 04:00", SetOff);
    let first = company(&mavie, "2026-12-25 04:00");
    assert!(first.is_some());

    // The owner says something else in between, and the day goes on after midnight.
    mavie.owner("2026-12-25 12:00", CheckIn(Movement));
    mavie.owner("2026-12-25 12:01", UndoCheckIn(Movement));
    for at in ["2026-12-25 12:02", "2026-12-25 18:59"] {
        assert_eq!(company(&mavie, at), first, "{at}");
    }

    // Nothing goes by who the owner is, or by what they did on the days before.
    let mut other = Mavie::new();
    other.owner("2026-11-02 12:00", SetOff);
    other.owner("2026-12-25 13:00", SetOff);
    assert_eq!(company(&other, "2026-12-25 13:00"), first);
}

#[test]
fn all_that_fit_have_their_turn_before_one_comes_again() {
    for choice in all_choices() {
        let mut mavie = moving_at(&choice);
        let named = on_the_way(&mut mavie, 60);
        let different = |days: &[Company]| {
            let names = days.iter().map(|it| format!("{it:?}"));
            names.collect::<BTreeSet<_>>().len()
        };
        let all = different(&named);

        let least = if choice.contains(&Treadmill) { 4 } else { 3 };
        assert!(all >= least, "{choice:?} has {all}");
        for round in named.windows(all) {
            assert_eq!(different(round), all, "{choice:?}: {round:?}");
        }
        // Or an owner with the same weekday each week would always hear the same.
        assert_ne!(all % 7, 0, "{choice:?}");
    }
}

#[test]
fn an_episode_needs_the_treadmill() {
    for choice in all_choices() {
        let named = on_the_way(&mut moving_at(&choice), 30);
        let has_treadmill = choice.contains(&Treadmill);
        assert_eq!(named.contains(&Episode), has_treadmill, "{choice:?}");
    }

    // Also once it is switched off on a way that began with one.
    let days = on_the_way(&mut Mavie::new(), 30);
    let day = days.iter().position(|it| *it == Episode).unwrap();
    let at = Mavie::new()
        .now("2026-12-25 12:00")
        .saturating_add((day as i64).days());
    let at = at.strftime("%Y-%m-%d %H:%M").to_string();
    let mut mavie = Mavie::new();
    mavie.owner(&at, set_day(&at[..10], DayKind::Home));
    mavie.owner(&at, SetOff);
    assert_eq!(company(&mavie, &at), Some(Episode));
    let without: [MovementPlace; 3] = [Gym, Home, Outside];
    mavie.choose_places(&at, &without);
    assert_eq!(mavie.situation(&at), OnTheWay);
    assert_ne!(company(&mavie, &at), Some(Episode));
}

#[test]
fn an_older_backend_names_none() {
    let mut mavie = Mavie::new();
    let at = "2026-12-25 12:00";
    mavie.owner(at, SetOff);
    let mut older = serde_json::to_value(mavie.screen(at)).unwrap();
    older.as_object_mut().unwrap().remove("company").unwrap();

    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.company(&mavie.now(at)), None);
    assert_eq!(older.situation(&mavie.now(at)), OnTheWay);
}

#[test]
fn what_is_sent_keeps_its_names() {
    for (company, name) in [
        (CheerfulMusic, "cheerful_music"),
        (Podcast, "podcast"),
        (OldMusic, "old_music"),
        (Episode, "episode"),
        (Audiobook, "audiobook"),
        (FunnyPodcast, "funny_podcast"),
    ] {
        assert_eq!(serde_json::to_value(company).unwrap(), name);
    }
}
