//! "Only something smaller today": an episode on the treadmill or ten minutes at home, in place
//! of the way there.

mod common;

use common::{Mavie, answer, pick, set_day, write_fuel};
use mavie_rules::{
    Action::{
        self, CheckIn, EndMeeting, InMeeting, Rest, SetOff, ShrinkTo, TakeBackSkip, UndoCheckIn,
    },
    Answer::Skip,
    DayKind::{Home, Office},
    Habit::Movement,
    Message::{self, NudgeOnTheWay, NudgeTinyVersion},
    MovementSlot::{AfterWork, Lunch},
    Screen,
    Situation::{self, GetUp, OfficeDay, OnTheWay, Planned, Question, Resting, Skipped, Started},
    TinyVersion::{self, AtHome, TreadmillEpisode},
};

// The 25th is a Friday, a Home Day.

/// Mavie at 13:00 on that day, at the first step for lunch.
fn at_the_first_step() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie
}

/// What is shown at 13:10 when the owner chose the episode at 13:00 and did this since.
fn episode_and_then(actions: &[&Action]) -> Situation {
    let mut mavie = at_the_first_step();
    mavie.owner("2026-12-25 13:00", ShrinkTo(TreadmillEpisode));
    for action in actions {
        mavie.owner("2026-12-25 13:10", (*action).clone());
    }
    mavie.situation("2026-12-25 13:10")
}

#[test]
fn the_treadmill_episode_is_offered_first() {
    assert_eq!(TinyVersion::ALL, [TreadmillEpisode, AtHome]);
}

#[test]
fn either_can_be_chosen_from_both_steps_and_then_only_needs_the_check_in() {
    for tiny in TinyVersion::ALL {
        for was_on_the_way in [false, true] {
            let mut mavie = at_the_first_step();
            if was_on_the_way {
                mavie.owner("2026-12-25 12:58", SetOff);
            }

            mavie.owner("2026-12-25 13:00", ShrinkTo(tiny));
            assert_eq!(mavie.situation("2026-12-25 13:00"), Situation::Tiny(tiny));
            assert!(!mavie.screen("2026-12-25 13:00").checked_in);

            mavie.owner("2026-12-25 13:05", CheckIn(Movement));
            assert_eq!(mavie.situation("2026-12-25 13:05"), Started);
        }
    }
}

#[test]
fn it_counts_exactly_like_a_full_session() {
    let checked_in = |step: Action| {
        let mut mavie = at_the_first_step();
        mavie.owner("2026-12-25 13:00", step);
        let after = mavie.owner("2026-12-25 13:05", CheckIn(Movement));
        let screen = mavie.screen("2026-12-25 13:05");
        let nudges = mavie.nudges_of("2026-12-25", after);
        (
            screen.checked_in,
            screen.flowers(),
            screen.todays_celebration(),
            nudges,
        )
    };

    let full = checked_in(SetOff);

    assert_eq!(full.1, [true, false, false]);
    for tiny in TinyVersion::ALL {
        assert_eq!(checked_in(ShrinkTo(tiny)), full);
    }
}

#[test]
fn the_step_stands_until_the_day_ends_also_at_night() {
    let mut mavie = at_the_first_step();
    mavie.owner("2026-12-25 13:00", ShrinkTo(AtHome));

    for later in ["2026-12-25 19:00", "2026-12-25 22:00", "2026-12-26 03:59"] {
        assert_eq!(
            mavie.situation(later),
            Situation::Tiny(AtHome),
            "at {later}"
        );
    }
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn what_ends_the_way_there_ends_it_too() {
    let episode = Situation::Tiny(TreadmillEpisode);
    let office = &set_day("2026-12-25", Office);
    let home = &set_day("2026-12-25", Home);
    for (actions, expected) in [
        (&[&pick(AfterWork)][..], Planned(AfterWork)),
        (&[&answer(Skip)], Skipped),
        (&[&answer(Skip), &TakeBackSkip], Question),
        (&[&InMeeting, &EndMeeting], GetUp(Lunch)),
        (&[&SetOff], OnTheWay),
        (&[&ShrinkTo(AtHome)], Situation::Tiny(AtHome)),
        // These only cover it.
        (&[&Rest], Resting),
        (&[&Rest, &TakeBackSkip], episode),
        (&[office], OfficeDay),
        (&[office, home], episode),
        (&[&CheckIn(Movement), &UndoCheckIn(Movement)], episode),
        // And these change nothing.
        (&[&pick(Lunch)], episode),
        (&[&ShrinkTo(TreadmillEpisode)], episode),
    ] {
        assert_eq!(episode_and_then(actions), expected, "after {actions:?}");
    }
}

#[test]
fn choosing_one_after_a_skip_takes_it_back() {
    for skip in [answer(Skip), Rest] {
        let mut mavie = at_the_first_step();
        mavie.owner("2026-12-25 12:50", skip);

        mavie.owner("2026-12-25 12:51", ShrinkTo(AtHome));

        assert_eq!(mavie.situation("2026-12-25 12:51"), Situation::Tiny(AtHome));
    }
}

#[test]
fn it_is_a_step_of_the_launch_sequence_with_nothing_to_read() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", write_fuel(1, "Subir a serra"));
    mavie.owner("2026-12-25 12:50", pick(Lunch));
    let now = mavie.now("2026-12-25 12:50");
    assert!(mavie.screen("2026-12-25 12:50").note_of_day(&now).is_some());

    mavie.owner("2026-12-25 12:50", ShrinkTo(TreadmillEpisode));

    let screen = mavie.screen("2026-12-25 12:50");
    assert_eq!(screen.note_of_day(&now), None);
    assert!(screen.situation(&now).is_launch_sequence());
    // So "can't right now" still offers another slot.
    assert!(screen.can_change_slot(&now));
}

type Sent = Vec<(String, Message)>;

/// The nudges of Friday that follow once the owner did this, with lunch as the slot.
fn nudges_after(mavie: &mut Mavie, at: &str, action: Action) -> Sent {
    let outcome = mavie.owner(&format!("2026-12-25 {at}"), action);
    mavie.nudges_of("2026-12-25", outcome)
}

fn at(times: &[&str], message: Message) -> Sent {
    let sent = times.iter().map(|at| ((*at).to_owned(), message));
    sent.collect()
}

#[test]
fn nudges_wait_ten_minutes_as_on_the_way_but_ask_about_starting() {
    for tiny in TinyVersion::ALL {
        let mut mavie = at_the_first_step();
        let sent = nudges_after(&mut mavie, "12:50", ShrinkTo(tiny));
        let expected = at(&["13:00", "13:10", "13:20"], NudgeTinyVersion);
        assert_eq!(sent, expected);
    }
}

#[test]
fn a_change_of_mind_gives_time_again_but_a_repeated_tap_does_not() {
    let shrunk = || {
        let mut mavie = at_the_first_step();
        mavie.owner("2026-12-25 12:50", ShrinkTo(TreadmillEpisode));
        mavie
    };

    let again = nudges_after(&mut shrunk(), "12:54", ShrinkTo(TreadmillEpisode));
    assert_eq!(again, at(&["13:00", "13:10", "13:20"], NudgeTinyVersion));
    let other = nudges_after(&mut shrunk(), "12:54", ShrinkTo(AtHome));
    assert_eq!(other, at(&["13:04", "13:14", "13:24"], NudgeTinyVersion));
    let full = nudges_after(&mut shrunk(), "12:54", SetOff);
    assert_eq!(full, at(&["13:04", "13:14", "13:24"], NudgeOnTheWay));
    let done = nudges_after(&mut shrunk(), "12:54", CheckIn(Movement));
    assert_eq!(done, []);
}

#[test]
fn a_fresh_screen_tells_whether_the_choice_was_saved() {
    let mut mavie = at_the_first_step();
    let tapped = mavie.now("2026-12-25 13:00");
    let lacks = |mavie: &Mavie, action| {
        let fresh = mavie.screen("2026-12-25 13:01");
        fresh.lacks(&action, &tapped)
    };
    mavie.owner("2026-12-25 12:59", SetOff);
    assert!(lacks(&mavie, ShrinkTo(AtHome)));

    mavie.owner("2026-12-25 13:00", ShrinkTo(AtHome));

    assert!(!lacks(&mavie, ShrinkTo(AtHome)));
    assert!(lacks(&mavie, ShrinkTo(TreadmillEpisode)));
    assert!(lacks(&mavie, SetOff));

    mavie.owner("2026-12-25 13:00", Rest);
    assert!(lacks(&mavie, ShrinkTo(AtHome)));
}

#[test]
fn what_was_stored_or_sent_before_there_were_any_is_the_way_to_the_gym() {
    let older = r#"{"check_ins":[],"set_off":{"day":"2026-12-25","at":"2026-12-25T16:00:00Z"}}"#;
    let mavie = Mavie::stored(older);
    assert_eq!(mavie.situation("2026-12-25 13:10"), OnTheWay);

    let mut mavie = at_the_first_step();
    mavie.owner("2026-12-25 13:00", ShrinkTo(AtHome));
    let mut older = serde_json::to_value(mavie.screen("2026-12-25 13:10")).unwrap();
    older.as_object_mut().unwrap().remove("tiny").unwrap();
    let older: Screen = serde_json::from_value(older).unwrap();
    assert_eq!(older.situation(&mavie.now("2026-12-25 13:10")), OnTheWay);
}
