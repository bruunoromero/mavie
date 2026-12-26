//! A Theme is offered once a fortnight, quietly on the home, and an accepted one goes along in the
//! Launch Sequence.

mod common;

use common::{Mavie, all_choices, answer, moving_at, pick, set_day, themes_at};
use mavie_rules::{
    Action::{
        self, AcceptTheme, CheckIn, DeclineTheme, EndMeeting, EndTheme, InMeeting, Rest, SetOff,
        ShrinkTo,
    },
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    MovementPlace::{self, Gym, Outside, Treadmill},
    MovementSlot::{AfterWork, Lunch},
    Proposal, Screen,
    Theme::{
        self, BackAndForth, CharacterWorkout, DanceFloor, NewPlaylist, OldFavorite, SavedEpisode,
        SurpriseMachine, WalkWithStory,
    },
    TinyVersion::{self, AtGym, AtHome, TreadmillEpisode, WalkOutside},
};

// The 24th of December is a Thursday, and so an Office Day: a calm home all day until 20:00. Its
// fortnight ends with the 6th of January, and the next with the 20th.

fn offered(mavie: &Mavie, at: &str) -> Option<Theme> {
    match mavie.screen(at).proposal(&mavie.now(at))? {
        Proposal::Theme(theme) => Some(theme),
        Proposal::BoredomQuestion | Proposal::TwoDays => None,
    }
}

fn opened(at: &str) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event(at, AppOpened);
    mavie
}

/// What is offered when the owner opens the app then.
fn offered_on_opening(mavie: &mut Mavie, at: &str) -> Option<Theme> {
    mavie.event(at, AppOpened);
    offered(mavie, at)
}

/// The Theme of the Launch Sequence, or of what else the home shows then.
fn along(mavie: &Mavie, at: &str) -> Option<Theme> {
    mavie.screen(at).theme_to_go_with(&mavie.now(at))
}

#[test]
fn one_is_offered_each_fortnight_and_stands_for_a_day() {
    let mut mavie = opened("2026-12-24 09:00");
    assert_eq!(offered(&mavie, "2026-12-24 09:00"), Some(NewPlaylist));
    assert_eq!(
        offered_on_opening(&mut mavie, "2026-12-24 19:59"),
        Some(NewPlaylist)
    );

    // Nobody answered, and it never comes up again.
    for day in ["2026-12-25", "2026-12-28", "2027-01-06"] {
        let at = format!("{day} 09:00");
        assert_eq!(offered_on_opening(&mut mavie, &at), None, "{day}");
    }
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(SavedEpisode)
    );
}

#[test]
fn an_accepted_one_stays_until_the_fortnight_ends() {
    let mut mavie = opened("2026-12-24 09:00");
    assert_eq!(mavie.screen("2026-12-24 09:00").theme, None);

    mavie.owner("2026-12-24 09:01", AcceptTheme(NewPlaylist));

    assert_eq!(offered(&mavie, "2026-12-24 09:01"), None);
    assert_eq!(mavie.screen("2026-12-24 09:01").theme, Some(NewPlaylist));
    assert_eq!(mavie.screen("2027-01-06 23:00").theme, Some(NewPlaylist));
    assert_eq!(mavie.screen("2027-01-07 09:00").theme, None);
}

#[test]
fn declining_is_final_for_the_fortnight() {
    let mut mavie = opened("2026-12-24 09:00");

    mavie.owner("2026-12-24 09:01", DeclineTheme(NewPlaylist));
    // Such as a late request.
    mavie.owner("2026-12-24 09:02", AcceptTheme(NewPlaylist));

    assert_eq!(mavie.screen("2026-12-24 09:02").theme, None);
    for day in ["2026-12-24", "2026-12-25", "2027-01-06"] {
        let at = format!("{day} 09:03");
        assert_eq!(offered_on_opening(&mut mavie, &at), None, "{day}");
    }
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(SavedEpisode)
    );
}

#[test]
fn none_comes_again_before_all_were_offered() {
    let mut mavie = Mavie::new();
    let first = mavie.now("2026-12-24 09:00");
    let offered: Vec<_> = (0..9)
        .map(|fortnight| {
            let at = first.saturating_add(jiff::ToSpan::days(14 * fortnight));
            let at = at.strftime("%Y-%m-%d %H:%M").to_string();
            // Whatever the owner says to them.
            let theme = offered_on_opening(&mut mavie, &at).unwrap();
            match fortnight % 3 {
                0 => mavie.owner(&at, AcceptTheme(theme)),
                1 => mavie.owner(&at, DeclineTheme(theme)),
                _ => mavie.event(&at, AppOpened),
            };
            theme
        })
        .collect();

    let all = [
        NewPlaylist,
        SavedEpisode,
        OldFavorite,
        BackAndForth,
        SurpriseMachine,
        WalkWithStory,
        DanceFloor,
        NewPlaylist,
        SavedEpisode,
    ];
    assert_eq!(offered, all);
}

#[test]
fn it_waits_for_a_calm_home() {
    let day = "2026-12-25";
    let busy: [(&str, Vec<Action>); 8] = [
        ("04:30", vec![]),
        ("18:45", vec![]),
        ("20:00", vec![]),
        ("20:01", vec![CheckIn(Movement)]),
        ("12:00", vec![SetOff]),
        ("12:00", vec![ShrinkTo(AtHome)]),
        ("12:00", vec![InMeeting]),
        ("12:00", vec![Rest]),
    ];
    for (time, actions) in busy {
        let mut mavie = Mavie::new();
        let at = format!("{day} {time}");
        for action in &actions {
            mavie.owner(&at, action.clone());
        }
        assert_eq!(
            offered_on_opening(&mut mavie, &at),
            None,
            "{at} {actions:?}"
        );

        // On any later day of the fortnight.
        let later = "2027-01-07 09:00";
        assert_eq!(offered_on_opening(&mut mavie, later), Some(NewPlaylist));
        assert_eq!(offered_on_opening(&mut mavie, "2027-01-08 04:00"), None);
    }

    let calm = [
        vec![],
        vec![pick(AfterWork)],
        vec![answer(Skip)],
        vec![CheckIn(Movement)],
        vec![set_day(day, Office)],
    ];
    for actions in calm {
        let mut mavie = Mavie::new();
        let at = "2026-12-25 12:00";
        for action in &actions {
            mavie.owner(at, action.clone());
        }
        assert_eq!(
            offered_on_opening(&mut mavie, at),
            Some(NewPlaylist),
            "{actions:?}"
        );
    }

    // A day that became a Home Day too late for any slot.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 19:30", set_day("2026-12-24", Home));
    assert_eq!(
        offered_on_opening(&mut mavie, "2026-12-24 19:30"),
        Some(NewPlaylist)
    );
}

#[test]
fn an_answer_that_brings_a_calm_home_brings_it_too() {
    let mut mavie = opened("2026-12-25 18:50");
    mavie.owner("2026-12-25 18:51", CheckIn(Movement));
    assert_eq!(offered(&mavie, "2026-12-25 18:51"), Some(NewPlaylist));
}

#[test]
fn a_comeback_has_none() {
    // Friday, Saturday and Sunday went by without a check-in, and Tuesday is the next Home Day.
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 20:30", AppOpened);

    assert_eq!(offered_on_opening(&mut mavie, "2026-12-29 09:00"), None);
    assert_eq!(
        offered_on_opening(&mut mavie, "2026-12-30 09:00"),
        Some(NewPlaylist)
    );
}

#[test]
fn it_is_out_of_the_way_while_something_else_matters() {
    let mut mavie = opened("2026-12-25 11:00");
    let kept = mavie.screen("2026-12-25 11:00");
    let shows = |screen: &Screen, at: &str| screen.proposal(&mavie.now(at)).is_some();
    assert!(shows(&kept, "2026-12-25 18:44"));
    assert!(!shows(&kept, "2026-12-25 18:45"));

    mavie.owner("2026-12-25 11:01", InMeeting);
    assert_eq!(offered(&mavie, "2026-12-25 11:01"), None);
    mavie.owner("2026-12-25 11:02", EndMeeting);
    mavie.owner("2026-12-25 11:03", pick(Lunch));
    assert_eq!(offered(&mavie, "2026-12-25 11:03"), Some(NewPlaylist));
}

#[test]
fn only_the_owner_using_the_app_brings_one() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 09:00", AlarmFired);
    assert_eq!(offered(&mavie, "2026-12-24 09:00"), None);
    // The fortnight counts from the first day of all the same.
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-06 09:00"),
        Some(NewPlaylist)
    );
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(SavedEpisode)
    );
}

#[test]
fn an_absence_uses_none_up() {
    let mut mavie = opened("2026-12-24 09:00");
    let wake = mavie.event("2026-12-24 09:00", AppOpened).next_wake;
    mavie.alarms_until("2027-03-03 23:00", wake);

    assert_eq!(
        offered_on_opening(&mut mavie, "2027-03-04 09:00"),
        Some(SavedEpisode)
    );
}

#[test]
fn an_accepted_one_goes_along_in_the_launch_sequence() {
    let mut mavie = opened("2026-12-25 09:00");
    assert_eq!(along(&mavie, "2026-12-25 18:45"), None);
    mavie.owner("2026-12-25 09:00", AcceptTheme(NewPlaylist));

    // There is nothing to do yet.
    assert_eq!(along(&mavie, "2026-12-25 18:44"), None);
    assert_eq!(along(&mavie, "2026-12-25 18:45"), Some(NewPlaylist));
    mavie.owner("2026-12-25 18:46", SetOff);
    assert_eq!(along(&mavie, "2026-12-25 18:46"), Some(NewPlaylist));
    mavie.owner("2026-12-25 18:47", CheckIn(Movement));
    assert_eq!(along(&mavie, "2026-12-25 18:47"), None);

    // The last Home Day of the fortnight, and the first of the next.
    assert_eq!(along(&mavie, "2027-01-05 18:45"), None, "a Comeback");
    mavie.owner("2027-01-03 12:00", CheckIn(Movement));
    assert_eq!(along(&mavie, "2027-01-05 18:45"), Some(NewPlaylist));
    assert_eq!(along(&mavie, "2027-01-08 18:45"), None);
}

#[test]
fn a_tiny_version_only_takes_what_fits_it() {
    let fitting = [
        (NewPlaylist, &[AtHome, WalkOutside, AtGym][..]),
        (SavedEpisode, &[TreadmillEpisode]),
        (OldFavorite, &[AtGym]),
        (BackAndForth, &TinyVersion::ALL),
        (SurpriseMachine, &[AtGym]),
        (WalkWithStory, &[WalkOutside, AtGym]),
        (DanceFloor, &[AtHome]),
    ];
    let mut mavie = Mavie::new();
    let first = mavie.now("2026-12-25 12:00");
    for (fortnight, (theme, fitting)) in (0..).zip(fitting) {
        let at = first.saturating_add(jiff::ToSpan::days(14 * fortnight));
        let at = at.strftime("%Y-%m-%d %H:%M").to_string();
        // It makes the home calm, whatever the days before were.
        mavie.owner(&at, CheckIn(Movement));
        assert_eq!(offered(&mavie, &at), Some(theme));
        mavie.owner(&at, AcceptTheme(theme));
        mavie.owner(&at, Action::UndoCheckIn(Movement));

        for tiny in TinyVersion::ALL {
            mavie.owner(&at, ShrinkTo(tiny));
            let goes_along = fitting.contains(&tiny).then_some(theme);
            assert_eq!(along(&mavie, &at), goes_along, "{tiny:?}");
        }
    }
}

#[test]
fn an_accepted_one_can_be_ended_early() {
    let mut mavie = opened("2026-12-24 09:00");
    mavie.owner("2026-12-24 09:00", AcceptTheme(NewPlaylist));
    mavie.owner("2026-12-26 09:00", EndTheme(SavedEpisode));
    assert_eq!(mavie.screen("2026-12-26 09:00").theme, Some(NewPlaylist));

    mavie.owner("2026-12-26 09:00", EndTheme(NewPlaylist));

    assert_eq!(mavie.screen("2026-12-26 09:00").theme, None);
    assert_eq!(offered_on_opening(&mut mavie, "2026-12-28 09:00"), None);
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(SavedEpisode)
    );
}

#[test]
fn a_late_or_strange_answer_changes_nothing() {
    let mut mavie = opened("2026-12-24 09:00");
    mavie.owner("2026-12-24 09:00", AcceptTheme(SavedEpisode));
    mavie.owner("2026-12-24 09:00", DeclineTheme(SavedEpisode));
    assert_eq!(mavie.screen("2026-12-24 09:00").theme, None);
    assert_eq!(offered(&mavie, "2026-12-24 09:00"), Some(NewPlaylist));

    // It was over with its day.
    mavie.owner("2026-12-25 09:00", AcceptTheme(NewPlaylist));
    assert_eq!(mavie.screen("2026-12-25 09:00").theme, None);

    let mut mavie = opened("2026-12-24 09:00");
    for _ in 0..2 {
        mavie.owner("2026-12-24 09:00", AcceptTheme(NewPlaylist));
    }
    mavie.owner("2026-12-24 09:00", DeclineTheme(NewPlaylist));
    assert_eq!(mavie.screen("2026-12-24 09:00").theme, Some(NewPlaylist));
}

#[test]
fn travelling_back_a_day_brings_no_other() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    mavie.event("2026-12-24 09:00", AppOpened);
    mavie.travel_to(common::SAO_PAULO);

    assert_eq!(offered_on_opening(&mut mavie, "2026-12-23 21:30"), None);
    assert_eq!(
        offered_on_opening(&mut mavie, "2026-12-24 09:00"),
        Some(NewPlaylist)
    );
}

#[test]
fn a_fresh_screen_tells_whether_an_answer_was_saved() {
    let mut mavie = opened("2026-12-24 09:00");
    let tapped = mavie.now("2026-12-24 09:00");
    let lacks = |mavie: &Mavie, at: &str, action: Action| mavie.screen(at).lacks(&action, &tapped);
    let at = "2026-12-24 09:01";
    assert!(lacks(&mavie, at, AcceptTheme(NewPlaylist)));
    assert!(lacks(&mavie, at, DeclineTheme(NewPlaylist)));
    // The next day's proves nothing.
    assert!(!lacks(&mavie, "2026-12-25 09:01", AcceptTheme(NewPlaylist)));

    mavie.owner(at, AcceptTheme(NewPlaylist));
    assert!(!lacks(&mavie, at, AcceptTheme(NewPlaylist)));
    assert!(lacks(&mavie, "2026-12-26 09:01", EndTheme(NewPlaylist)));

    mavie.owner(at, EndTheme(NewPlaylist));
    assert!(!lacks(&mavie, at, EndTheme(NewPlaylist)));
}

#[test]
fn what_an_older_version_stored_or_sent_has_none() {
    // Its fortnights begin with the first event of this version.
    let mut mavie = Mavie::stored(r#"{ "remembers_since": "2026-12-01" }"#);
    mavie.event("2026-12-16 12:00", AlarmFired);
    assert_eq!(
        offered_on_opening(&mut mavie, "2026-12-24 09:00"),
        Some(NewPlaylist)
    );
    assert_eq!(offered_on_opening(&mut mavie, "2026-12-28 09:00"), None);
    assert_eq!(
        offered_on_opening(&mut mavie, "2026-12-30 09:00"),
        Some(SavedEpisode)
    );

    mavie.owner("2026-12-30 09:00", AcceptTheme(SavedEpisode));
    let mut older = serde_json::to_value(mavie.screen("2026-12-30 09:00")).unwrap();
    for field in ["theme", "offered_theme"] {
        older.as_object_mut().unwrap().remove(field).unwrap();
    }
    let older: Screen = serde_json::from_value(older).unwrap();
    assert_eq!(older.theme, None);
    assert_eq!(older.proposal(&mavie.now("2026-12-30 09:00")), None);
}

/// With what a version stored that still offered the eighth Theme, after it had these.
fn who_had(themes: &str, more: &str) -> Mavie {
    Mavie::stored(&format!(
        r#"{{
            "remembers_since": "2026-12-01",
            "themes": {{ "count_from": "2026-12-24", "had": [{themes}], {more} }},
            "proposed": {{
                "day": "2026-12-24",
                "proposal": {{ "theme": "character_workout" }}
            }}
        }}"#
    ))
}

const SEVEN: &str = r#""new_playlist", "saved_episode", "old_favorite", "back_and_forth",
    "surprise_machine", "walk_with_story", "dance_floor""#;

#[test]
fn one_that_is_not_offered_any_more_stays_until_its_fortnight_ends() {
    let accepted = r#""last_turn": "2026-12-24", "accepted": ["character_workout", "2026-12-24"]"#;
    let mut mavie = who_had(&format!(r#"{SEVEN}, "character_workout""#), accepted);

    assert_eq!(
        mavie.screen("2027-01-06 23:00").theme,
        Some(CharacterWorkout)
    );
    mavie.owner("2026-12-25 12:00", ShrinkTo(AtHome));
    assert_eq!(along(&mavie, "2026-12-25 12:00"), Some(CharacterWorkout));
    mavie.owner("2026-12-25 12:01", CheckIn(Movement));

    assert_eq!(mavie.screen("2027-01-07 09:00").theme, None);
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(NewPlaylist)
    );
}

#[test]
fn one_that_was_offered_before_an_update_can_still_be_answered() {
    let last = r#""last_turn": "2026-12-24""#;
    for (answer, goes_along) in [
        (AcceptTheme(CharacterWorkout), Some(CharacterWorkout)),
        (DeclineTheme(CharacterWorkout), None),
    ] {
        let mut mavie = who_had(r#""character_workout""#, last);
        assert_eq!(offered(&mavie, "2026-12-24 09:00"), Some(CharacterWorkout));

        mavie.owner("2026-12-24 09:01", answer);

        assert_eq!(offered(&mavie, "2026-12-24 09:01"), None);
        assert_eq!(mavie.screen("2026-12-24 09:01").theme, goes_along);
    }
}

#[test]
fn a_round_that_began_before_an_update_leaves_none_out() {
    // Whoever chose it early still has the others to come.
    let had = SEVEN.replace(r#", "dance_floor""#, r#", "character_workout""#);
    let mut mavie = who_had(&had, r#""last_turn": "2026-12-24""#);
    for (day, theme) in [
        ("2027-01-07", DanceFloor),
        ("2027-01-21", NewPlaylist),
        ("2027-02-04", SavedEpisode),
    ] {
        let at = format!("{day} 09:00");
        assert_eq!(offered_on_opening(&mut mavie, &at), Some(theme), "{day}");
    }

    // Whoever had all the others begins anew.
    let mut mavie = who_had(SEVEN, r#""last_turn": "2026-12-24""#);
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(NewPlaylist)
    );
}

/// At 09:00 on the first day of each of so many fortnights from 2026-12-25 on.
fn fortnights(count: i64) -> Vec<String> {
    let first = Mavie::new().now("2026-12-25 09:00");
    let days = (0..count).map(|it| first.saturating_add(jiff::ToSpan::days(14 * it)));
    days.map(|at| at.strftime("%Y-%m-%d %H:%M").to_string())
        .collect()
}

#[test]
fn only_those_for_the_places_are_offered_and_all_of_them_before_one_comes_again() {
    for choice in all_choices() {
        let mut mavie = moving_at(&choice);
        let expected = themes_at(&choice);
        let offered: Vec<_> = fortnights(15)
            .iter()
            .map(|at| {
                mavie.owner(at, CheckIn(Movement));
                offered_on_opening(&mut mavie, at).unwrap()
            })
            .collect();
        let rounds: Vec<_> = expected.iter().copied().cycle().take(15).collect();
        assert_eq!(offered, rounds, "{choice:?}");
    }
}

#[test]
fn places_that_change_in_the_middle_of_a_round_leave_it_as_it_is() {
    let by_default = [Gym, Treadmill, MovementPlace::Home];
    let mut mavie = Mavie::new();
    let choices = [
        (&by_default[..], NewPlaylist),
        (&by_default, SavedEpisode),
        (&[Outside], BackAndForth),
        (&[Outside], WalkWithStory),
        // All that fit had their turn.
        (&[Outside], NewPlaylist),
        (&by_default, OldFavorite),
        (&by_default, SurpriseMachine),
        (&by_default, DanceFloor),
        // Now all had one.
        (&by_default, NewPlaylist),
    ];
    for (at, (choice, expected)) in fortnights(9).iter().zip(choices) {
        // Too early for an offer, or the first change would bring one.
        mavie.choose_places(&at.replace("09:00", "04:30"), choice);
        mavie.owner(at, CheckIn(Movement));
        assert_eq!(offered_on_opening(&mut mavie, at), Some(expected), "{at}");
    }
}

#[test]
fn an_offer_goes_when_its_place_does_and_an_accepted_one_stays() {
    // The second fortnight has the episode.
    let mut mavie = opened("2026-12-24 09:00");
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-07 09:00"),
        Some(SavedEpisode)
    );
    let mut accepted = mavie.clone();
    accepted.owner("2027-01-07 09:01", AcceptTheme(SavedEpisode));

    mavie.choose_places("2027-01-07 09:02", &[Gym]);
    assert_eq!(offered(&mavie, "2027-01-07 09:02"), None);
    for day in ["2027-01-07", "2027-01-08", "2027-01-20"] {
        let at = format!("{day} 09:04");
        assert_eq!(offered_on_opening(&mut mavie, &at), None, "{day}");
    }
    assert_eq!(
        offered_on_opening(&mut mavie, "2027-01-21 09:00"),
        Some(OldFavorite)
    );

    accepted.owner("2027-01-08 09:00", CheckIn(Movement));
    accepted.choose_places("2027-01-08 09:02", &[Gym]);
    let theme = |at: &str| accepted.screen(at).theme;
    assert_eq!(theme("2027-01-20 23:00"), Some(SavedEpisode));
    assert_eq!(theme("2027-01-21 09:00"), None);
    assert_eq!(along(&accepted, "2027-01-09 18:45"), Some(SavedEpisode));
}

/// Mavie on the first day of the second fortnight, which offers the episode, whose place the owner
/// then switches off at 09:01.
fn offer_without_its_place() -> Mavie {
    let mut mavie = opened("2026-12-24 09:00");
    let offered = offered_on_opening(&mut mavie, "2027-01-07 09:00");
    assert_eq!(offered, Some(SavedEpisode));
    mavie.choose_places("2027-01-07 09:01", &[Gym]);
    mavie
}

#[test]
fn an_answer_to_an_offer_counts_also_if_its_place_was_switched_off_meanwhile() {
    // Such as in an app that is open on another device.
    let at = "2027-01-07 09:02";
    let mut mavie = offer_without_its_place();
    // Neither another one nor on another day.
    mavie.owner(at, AcceptTheme(OldFavorite));
    assert_eq!(mavie.screen(at).theme, None);
    let mut late = mavie.clone();
    late.owner("2027-01-08 09:00", AcceptTheme(SavedEpisode));
    assert_eq!(late.screen("2027-01-08 09:00").theme, None);

    let mut declined = mavie.clone();
    mavie.owner(at, AcceptTheme(SavedEpisode));
    mavie.owner(at, DeclineTheme(SavedEpisode));
    assert_eq!(mavie.screen(at).theme, Some(SavedEpisode));
    assert_eq!(mavie.screen("2027-01-20 23:00").theme, Some(SavedEpisode));

    // Declining stays final, also if its place comes back.
    declined.owner(at, DeclineTheme(SavedEpisode));
    declined.owner(at, AcceptTheme(SavedEpisode));
    declined.choose_places("2027-01-07 09:03", &MovementPlace::ALL);
    assert_eq!(offered(&declined, "2027-01-07 09:03"), None);
    assert_eq!(declined.screen("2027-01-07 09:03").theme, None);
}

#[test]
fn an_offer_that_went_with_its_place_does_not_prove_that_the_answer_was_saved() {
    let mut mavie = offer_without_its_place();
    let at = "2027-01-07 09:02";
    let lacks = |mavie: &Mavie, theme| {
        let screen = mavie.screen(at);
        screen.lacks(&AcceptTheme(theme), &mavie.now(at))
    };
    assert!(lacks(&mavie, SavedEpisode));
    mavie.owner(at, AcceptTheme(SavedEpisode));
    assert!(!lacks(&mavie, SavedEpisode));
}
