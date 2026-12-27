//! Where the owner moves: a Tiny Version names no other place.

mod common;

use common::{Mavie, all_choices, moving_at, pick};
use mavie_rules::{
    Action::{CheckIn, Rest, Set, SetOff, Shrink, TakeBackSkip, UndoCheckIn},
    Clash::NoPlaceLeft,
    Habit::Movement,
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    MovementSlot::Lunch,
    Setting,
    Situation::{OnTheWay, Tiny},
    TinyVersion::{
        AtGym, AtHome, AtHomeOrOutside, EpisodeOrAtHome, EpisodeOrOutside, Outdoors,
        TreadmillEpisode,
    },
};

// The 25th is a Friday, a Home Day.

/// At 09:00 on that day.
fn turn(mavie: &mut Mavie, place: MovementPlace, is_on: bool) {
    mavie.owner(
        "2026-12-25 09:00",
        Set(Setting::MovementPlace { place, is_on }),
    );
}

fn places(mavie: &Mavie) -> Vec<MovementPlace> {
    let settings = mavie.screen("2026-12-25 09:00").settings;
    let is_on = |place: &MovementPlace| settings.movement_places.has(*place);
    MovementPlace::ALL.into_iter().filter(is_on).collect()
}

#[test]
fn the_three_of_before_are_on_and_each_can_be_changed() {
    let mut mavie = Mavie::new();
    assert_eq!(places(&mavie), [Gym, Treadmill, Home]);

    turn(&mut mavie, Outside, true);
    turn(&mut mavie, Treadmill, false);
    // Again, as when a request is repeated.
    turn(&mut mavie, Treadmill, false);

    assert_eq!(places(&mavie), [Gym, Home, Outside]);
}

#[test]
fn the_last_one_stays_on() {
    for choice in all_choices() {
        for place in &choice {
            let mut mavie = moving_at(&choice);
            let off = Setting::MovementPlace {
                place: *place,
                is_on: false,
            };
            let screen = mavie.screen("2026-12-25 09:00");
            let conflict = screen.settings.conflict(off);
            let is_last = choice.len() == 1;

            mavie.owner("2026-12-25 09:00", Set(off));

            let fresh = mavie.screen("2026-12-25 09:00");
            assert_eq!(fresh.settings.movement_places.has(*place), is_last);
            assert_eq!(
                fresh.lacks(&Set(off), &mavie.now("2026-12-25 09:00")),
                is_last
            );
            let clash = conflict.map(|it| (it.clash, it.instead));
            assert_eq!(clash, is_last.then_some((NoPlaceLeft, None)), "{choice:?}");
        }
    }
}

#[test]
fn something_smaller_is_one_suggestion_for_places_that_are_ticked() {
    let choices = [
        // What it is until the owner changes it.
        (&[Gym, Treadmill, Home][..], EpisodeOrAtHome),
        // Two are enough.
        (&[Gym, Treadmill, Home, Outside], EpisodeOrAtHome),
        (&[Treadmill, Home, Outside], EpisodeOrAtHome),
        (&[Treadmill, Home], EpisodeOrAtHome),
        (&[Gym, Treadmill, Outside], EpisodeOrOutside),
        (&[Treadmill, Outside], EpisodeOrOutside),
        (&[Gym, Home, Outside], AtHomeOrOutside),
        (&[Home, Outside], AtHomeOrOutside),
        (&[Gym, Treadmill], TreadmillEpisode),
        (&[Treadmill], TreadmillEpisode),
        (&[Gym, Home], AtHome),
        (&[Home], AtHome),
        (&[Gym, Outside], Outdoors),
        (&[Outside], Outdoors),
        // The way there is what it saves, so only if there is nothing else.
        (&[Gym], AtGym),
    ];
    assert_eq!(choices.len(), all_choices().len());
    for (choice, expected) in choices {
        let screen = moving_at(choice).screen("2026-12-25 13:00");
        assert_eq!(screen.tiny_version(), expected, "{choice:?}");
    }
}

#[test]
fn the_picture_is_where_the_suggestion_begins() {
    for (version, place) in [
        (EpisodeOrAtHome, Treadmill),
        (EpisodeOrOutside, Treadmill),
        (AtHomeOrOutside, Home),
        (TreadmillEpisode, Treadmill),
        (AtHome, Home),
        (Outdoors, Outside),
        (AtGym, Gym),
    ] {
        assert_eq!(version.place(), place, "{version:?}");
    }
}

#[test]
fn a_place_switched_off_meanwhile_is_no_longer_named() {
    let mut mavie = moving_at(&[Treadmill, Home]);
    mavie.owner("2026-12-25 09:00", Shrink);

    turn(&mut mavie, Treadmill, false);

    assert_eq!(mavie.situation("2026-12-25 09:00"), Tiny);
    let screen = mavie.screen("2026-12-25 09:00");
    assert_eq!(screen.tiny_version(), AtHome);
}

#[test]
fn a_change_sends_nothing_and_ends_nothing_that_has_begun() {
    for step in [Shrink, SetOff] {
        for choice in all_choices() {
            let mut mavie = Mavie::new();
            mavie.owner("2026-12-25 12:00", pick(Lunch));
            let before = mavie.owner("2026-12-25 12:50", step.clone());
            let step_shown = mavie.situation("2026-12-25 12:50");

            for place in MovementPlace::ALL {
                let is_on = choice.contains(&place);
                let set = Set(Setting::MovementPlace { place, is_on });
                // Also when a nudge is due whose alarm is late.
                let after = mavie.clone().owner("2026-12-25 13:01", set.clone());
                assert_eq!(after.pushes, []);
                let after = mavie.owner("2026-12-25 12:55", set);
                assert_eq!(after.pushes, []);
                assert_eq!(after.next_wake, before.next_wake);
            }

            assert_eq!(mavie.situation("2026-12-25 12:55"), step_shown);
            for cover in [Rest, CheckIn(Movement)] {
                let mut mavie = mavie.clone();
                mavie.owner("2026-12-25 12:56", cover.clone());
                let uncover = match cover {
                    Rest => TakeBackSkip,
                    _ => UndoCheckIn(Movement),
                };
                mavie.owner("2026-12-25 12:57", uncover);
                assert_eq!(mavie.situation("2026-12-25 12:57"), step_shown);
            }
        }
    }
}

#[test]
fn the_way_there_leads_to_the_gym_if_it_can_then_outside_and_else_stays_at_home() {
    for choice in all_choices() {
        let expected = match () {
            () if choice.contains(&Gym) || choice.contains(&Treadmill) => Gym,
            () if choice.contains(&Outside) => Outside,
            () => Home,
        };
        let mut mavie = moving_at(&choice);
        mavie.owner("2026-12-25 13:00", SetOff);
        assert_eq!(mavie.situation("2026-12-25 13:00"), OnTheWay);
        let screen = mavie.screen("2026-12-25 13:00");
        assert_eq!(screen.way_leads_to(), expected, "{choice:?}");
    }
}

#[test]
fn what_is_stored_and_sent_keeps_its_names() {
    let off = r#"{"set":{"movement_place":{"place":"treadmill","is_on":false}}}"#;
    let action = Set(Setting::MovementPlace {
        place: Treadmill,
        is_on: false,
    });
    assert_eq!(serde_json::to_string(&action).unwrap(), off);
    for (place, name) in [(Gym, "gym"), (Home, "home"), (Outside, "outside")] {
        assert_eq!(serde_json::to_value(place).unwrap(), name);
    }
    // One that is missing is what it is without a choice.
    let some = r#"{"settings":{"movement_places":{"gym":false,"outside":true}}}"#;
    assert_eq!(places(&Mavie::stored(some)), [Treadmill, Home, Outside]);
    assert_eq!(
        places(&Mavie::stored(r#"{"settings":{}}"#)),
        [Gym, Treadmill, Home]
    );
}
