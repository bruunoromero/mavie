//! Where the owner moves: only the Tiny Versions for those places are offered.

mod common;

use common::{Mavie, pick};
use mavie_rules::{
    Action::{CheckIn, Rest, Set, SetOff, ShrinkTo, TakeBackSkip, UndoCheckIn},
    Clash::NoPlaceLeft,
    Habit::Movement,
    Message::NudgeTinyVersion,
    MovementPlace::{self, Gym, Home, Outside, Treadmill},
    MovementSlot::Lunch,
    Screen, Setting,
    Situation::{self, OnTheWay, Started},
    TinyVersion::{self, AtGym, AtHome, TreadmillEpisode, WalkOutside},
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

/// Every choice that the owner can make: each has at least one place.
fn all_choices() -> Vec<Vec<MovementPlace>> {
    let choice = |bits: u32| {
        let places = (0..).zip(MovementPlace::ALL);
        let ticked = places.filter(|(place, _)| bits & (1 << place) != 0);
        ticked.map(|(_, place)| place).collect()
    };
    (1..16).map(choice).collect()
}

/// Mavie after the owner made that choice at 09:00.
fn moving_at(choice: &[MovementPlace]) -> Mavie {
    let mut mavie = Mavie::new();
    // The first ones to go must not be the last ones.
    for is_on in [true, false] {
        for place in MovementPlace::ALL {
            if choice.contains(&place) == is_on {
                turn(&mut mavie, place, is_on);
            }
        }
    }
    assert_eq!(places(&mavie), choice);
    mavie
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
fn tiny_versions_follow_the_places_and_there_is_always_one() {
    let offered = |choice: &[MovementPlace]| -> Vec<TinyVersion> {
        moving_at(choice).screen("2026-12-25 13:00").tiny_versions()
    };
    for (choice, expected) in [
        // What it is until the owner changes it.
        (&[Gym, Treadmill, Home][..], &[TreadmillEpisode, AtHome][..]),
        (
            &[Gym, Treadmill, Home, Outside],
            &[TreadmillEpisode, AtHome, WalkOutside],
        ),
        (
            &[Treadmill, Home, Outside],
            &[TreadmillEpisode, AtHome, WalkOutside],
        ),
        (&[Treadmill, Home], &[TreadmillEpisode, AtHome]),
        (&[Gym, Treadmill, Outside], &[TreadmillEpisode, WalkOutside]),
        (&[Treadmill, Outside], &[TreadmillEpisode, WalkOutside]),
        (&[Gym, Home, Outside], &[AtHome, WalkOutside]),
        (&[Home, Outside], &[AtHome, WalkOutside]),
        (&[Gym, Treadmill], &[TreadmillEpisode]),
        (&[Treadmill], &[TreadmillEpisode]),
        (&[Gym, Home], &[AtHome]),
        (&[Home], &[AtHome]),
        (&[Gym, Outside], &[WalkOutside]),
        (&[Outside], &[WalkOutside]),
        // Ten minutes at the gym only if there is nothing else.
        (&[Gym], &[AtGym]),
    ] {
        assert_eq!(offered(choice), expected, "{choice:?}");
    }
}

#[test]
fn every_offer_leads_to_its_step_its_nudges_and_the_check_in() {
    for choice in all_choices() {
        for tiny in moving_at(&choice)
            .screen("2026-12-25 12:50")
            .tiny_versions()
        {
            let mut mavie = moving_at(&choice);
            mavie.owner("2026-12-25 09:01", pick(Lunch));

            let chosen = mavie.owner("2026-12-25 12:50", ShrinkTo(tiny));
            assert_eq!(mavie.situation("2026-12-25 12:50"), Situation::Tiny(tiny));

            let nudges = mavie.clone().nudges_of("2026-12-25", chosen);
            let expected = ["13:00", "13:10", "13:20"].map(|at| (at.to_owned(), NudgeTinyVersion));
            assert_eq!(nudges, expected, "{tiny:?}");

            let done = mavie.owner("2026-12-25 12:58", CheckIn(Movement));
            assert_eq!(mavie.situation("2026-12-25 12:58"), Started);
            assert_eq!(mavie.nudges_of("2026-12-25", done), []);
        }
    }
}

#[test]
fn an_older_app_takes_a_new_one_for_the_way_there() {
    for (tiny, older_reads) in [
        (TreadmillEpisode, Some("treadmill_episode")),
        (AtHome, Some("at_home")),
        (WalkOutside, None),
        (AtGym, None),
    ] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 12:50", ShrinkTo(tiny));

        let screen = serde_json::to_value(mavie.screen("2026-12-25 12:55")).unwrap();

        assert_eq!(screen["tiny"].as_str(), older_reads);
        assert_eq!(screen["set_off"], true);
        // And the app of today reads which one it is.
        let screen: Screen = serde_json::from_value(screen).unwrap();
        let now = mavie.now("2026-12-25 12:55");
        assert_eq!(screen.situation(&now), Situation::Tiny(tiny));
    }
}

#[test]
fn a_fresh_screen_tells_whether_a_new_one_was_saved() {
    let mut mavie = Mavie::new();
    let lacks = |mavie: &Mavie, action| {
        let tapped = mavie.now("2026-12-25 12:50");
        mavie.screen("2026-12-25 12:51").lacks(&action, &tapped)
    };
    mavie.owner("2026-12-25 12:50", SetOff);
    assert!(lacks(&mavie, ShrinkTo(WalkOutside)));

    mavie.owner("2026-12-25 12:50", ShrinkTo(WalkOutside));

    assert!(!lacks(&mavie, ShrinkTo(WalkOutside)));
    assert!(lacks(&mavie, ShrinkTo(AtGym)));
    assert!(lacks(&mavie, SetOff));
}

#[test]
fn a_change_sends_nothing_and_ends_nothing_that_has_begun() {
    for step in TinyVersion::ALL.map(ShrinkTo).into_iter().chain([SetOff]) {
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
fn a_tap_on_an_older_screen_still_counts() {
    // The place was switched off on another device, or an older app offers what it always did.
    for tiny in TinyVersion::ALL {
        for choice in all_choices() {
            let mut mavie = moving_at(&choice);
            mavie.owner("2026-12-25 13:00", ShrinkTo(tiny));
            assert_eq!(mavie.situation("2026-12-25 13:00"), Situation::Tiny(tiny));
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
    for (tiny, name) in [(WalkOutside, "walk_outside"), (AtGym, "at_gym")] {
        assert_eq!(serde_json::to_value(tiny).unwrap(), name);
    }
    // One that is missing is what it is without a choice.
    let some = r#"{"settings":{"movement_places":{"gym":false,"outside":true}}}"#;
    assert_eq!(places(&Mavie::stored(some)), [Treadmill, Home, Outside]);
    assert_eq!(
        places(&Mavie::stored(r#"{"settings":{}}"#)),
        [Gym, Treadmill, Home]
    );
}
