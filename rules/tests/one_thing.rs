//! Whole days with the app, from one thing that matters to the next. Whatever the owner does and
//! whatever time it gets, exactly one of them is shown.

mod common;

use common::{Mavie, answer, move_slot, pick, set_day};
use jiff::ToSpan;
use mavie_rules::{
    Action::{self, CheckIn, Later, Rest, SetOff, StartTestWeek, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Habit::Movement,
    MovementSlot::{self, AfterWork, BeforeWork, Lunch},
    Screen,
    Situation::{
        self, GetUp, HomeDay, Night, OfficeDay, Planned, Question, Skipped, Started, Unplanned,
    },
};

/// What is shown right after the owner did something.
fn after(mavie: &mut Mavie, local_time: &str, action: Action) -> Situation {
    mavie.owner(local_time, action);
    mavie.situation(local_time)
}

/// What the owner can still change the slot to.
fn others(mavie: &Mavie, local_time: &str) -> Vec<MovementSlot> {
    let now = mavie.now(local_time);
    mavie.screen(local_time).slots_to_change_to(&now)
}

fn says_good_morning(mavie: &Mavie, local_time: &str) -> bool {
    mavie
        .screen(local_time)
        .says_good_morning(&mavie.now(local_time))
}

// The 24th is a Thursday, an Office Day. The 25th and the 26th are Home Days.

#[test]
fn a_day_that_goes_as_planned() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.situation("2026-12-25 04:00"), Night);
    assert_eq!(mavie.situation("2026-12-25 05:00"), Question);

    let planned = after(&mut mavie, "2026-12-25 09:00", pick(Lunch));
    assert_eq!(planned, Planned(Lunch));
    assert_eq!(mavie.situation("2026-12-25 13:00"), GetUp(Lunch));

    let started = after(&mut mavie, "2026-12-25 13:10", CheckIn(Movement));
    assert_eq!(started, Started);
    assert_eq!(mavie.situation("2026-12-25 22:00"), Started);
    assert_eq!(mavie.situation("2026-12-26 03:59"), Started);

    // The day after starts from nothing.
    assert_eq!(mavie.situation("2026-12-26 04:00"), Night);
    assert_eq!(mavie.situation("2026-12-26 05:00"), Question);
}

#[test]
fn an_unanswered_day_never_runs_out_of_a_next_thing() {
    let mavie = Mavie::new();

    assert_eq!(mavie.situation("2026-12-25 18:44"), Question);
    assert_eq!(mavie.situation("2026-12-25 18:45"), GetUp(AfterWork));
    assert_eq!(mavie.situation("2026-12-25 20:00"), Night);
}

#[test]
fn a_late_start_still_counts() {
    let mut mavie = Mavie::new();
    let at_the_last_minute = after(&mut mavie, "2026-12-25 19:30", CheckIn(Movement));
    assert_eq!(at_the_last_minute, Started);
    let undone = after(&mut mavie, "2026-12-25 19:31", UndoCheckIn(Movement));
    assert_eq!(undone, GetUp(AfterWork));

    let after_midnight = after(&mut mavie, "2026-12-26 01:00", CheckIn(Movement));
    assert_eq!(after_midnight, Started);
    let undone = after(&mut mavie, "2026-12-26 01:01", UndoCheckIn(Movement));
    assert_eq!(undone, Night);
}

#[test]
fn a_slot_that_came_can_be_moved_skipped_started_or_left() {
    let came = || {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", pick(Lunch));
        assert_eq!(mavie.situation("2026-12-25 14:00"), GetUp(Lunch));
        mavie
    };
    let at = "2026-12-25 14:00";
    let later = pick(AfterWork);
    assert_eq!(after(&mut came(), at, later), Planned(AfterWork));
    assert_eq!(after(&mut came(), at, CheckIn(Movement)), Started);

    let mut mavie = came();
    assert_eq!(after(&mut mavie, at, answer(Skip)), Skipped);
    // Taking the skip back asks again rather than bringing back the old slot.
    assert_eq!(after(&mut mavie, at, TakeBackSkip), Question);

    let mut mavie = came();
    let office = after(&mut mavie, at, set_day("2026-12-25", Office));
    assert_eq!(office, OfficeDay);
    let home = after(&mut mavie, at, set_day("2026-12-25", Home));
    assert_eq!(home, GetUp(Lunch));

    assert_eq!(came().situation("2026-12-25 20:00"), Night);
}

#[test]
fn a_skipped_day_stays_quiet_until_the_owner_wants_otherwise() {
    let skipped = || {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", answer(Skip));
        mavie
    };
    let mut mavie = skipped();
    assert_eq!(mavie.situation("2026-12-25 11:00"), Skipped);
    assert_eq!(mavie.situation("2026-12-25 19:59"), Skipped);
    assert_eq!(mavie.situation("2026-12-25 20:00"), Night);
    assert_eq!(mavie.situation("2026-12-26 05:00"), Question);

    let started = after(&mut mavie, "2026-12-25 15:00", CheckIn(Movement));
    assert_eq!(started, Started);

    let mut mavie = skipped();
    let office = after(
        &mut mavie,
        "2026-12-25 10:00",
        set_day("2026-12-25", Office),
    );
    assert_eq!(office, OfficeDay);
    let home = after(&mut mavie, "2026-12-25 10:01", set_day("2026-12-25", Home));
    assert_eq!(home, Skipped);
    // Too late to ask again, so the day goes on without a slot.
    let taken_back = after(&mut mavie, "2026-12-25 19:10", TakeBackSkip);
    assert_eq!(taken_back, HomeDay);
}

#[test]
fn an_office_day_asks_for_nothing_but_takes_a_start() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.situation("2026-12-24 04:59"), Night);
    assert_eq!(mavie.situation("2026-12-24 05:00"), OfficeDay);
    assert_eq!(mavie.situation("2026-12-24 19:59"), OfficeDay);
    assert_eq!(mavie.situation("2026-12-24 20:00"), Night);
    assert_eq!(mavie.situation("2026-12-25 05:00"), Question);

    let started = after(&mut mavie, "2026-12-24 12:00", CheckIn(Movement));
    assert_eq!(started, Started);
    let undone = after(&mut mavie, "2026-12-24 12:01", UndoCheckIn(Movement));
    assert_eq!(undone, OfficeDay);
}

#[test]
fn an_office_day_that_ends_early_becomes_whatever_is_still_possible() {
    let home_at = |local_time: &str| {
        let mut mavie = Mavie::new();
        after(&mut mavie, local_time, set_day("2026-12-24", Home))
    };

    assert_eq!(home_at("2026-12-24 15:00"), Question);
    assert_eq!(home_at("2026-12-24 19:15"), HomeDay);
    assert_eq!(home_at("2026-12-24 21:00"), Night);
}

#[test]
fn leaving_for_the_office_late_is_still_an_office_day() {
    let mut mavie = Mavie::new();

    let office = after(
        &mut mavie,
        "2026-12-25 19:15",
        set_day("2026-12-25", Office),
    );

    assert_eq!(office, OfficeDay);
}

#[test]
fn undoing_a_start_finds_what_the_time_made_of_the_plan() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.owner("2026-12-25 12:00", CheckIn(Movement));

    let undone = after(&mut mavie, "2026-12-25 13:05", UndoCheckIn(Movement));

    assert_eq!(undone, GetUp(Lunch));
}

#[test]
fn an_app_without_days_still_offers_to_start_and_sleeps() {
    let mut mavie = Mavie::new();
    let older = |mavie: &Mavie, local_time: &str| {
        let mut screen = serde_json::to_value(mavie.screen(local_time)).unwrap();
        let fields = screen.as_object_mut().unwrap();
        fields.remove("days");
        fields.remove("answer");
        let screen: Screen = serde_json::from_value(screen).unwrap();
        let now = mavie.now(local_time);
        assert_eq!(screen.slots_to_change_to(&now), []);
        assert!(!screen.says_good_morning(&now));
        screen.situation(&now)
    };
    assert_eq!(older(&mavie, "2026-12-25 05:00"), Unplanned);
    assert_eq!(older(&mavie, "2026-12-25 20:00"), Night);

    mavie.owner("2026-12-25 11:00", CheckIn(Movement));
    assert_eq!(older(&mavie, "2026-12-25 11:00"), Started);
}

#[test]
fn a_planned_slot_can_change_until_its_launch_sequence() {
    let mut mavie = Mavie::new();
    assert_eq!(others(&mavie, "2026-12-25 09:00"), [], "still asked");

    mavie.owner("2026-12-25 09:00", pick(Lunch));
    let all = [BeforeWork, Lunch, AfterWork];
    assert_eq!(others(&mavie, "2026-12-25 09:00"), all);
    assert_eq!(others(&mavie, "2026-12-25 11:00"), [Lunch, AfterWork]);
    // From here on, "later" comes first.
    assert_eq!(others(&mavie, "2026-12-25 12:45"), []);
    mavie.owner("2026-12-25 12:46", SetOff);
    assert_eq!(others(&mavie, "2026-12-25 12:46"), []);
}

#[test]
fn whoever_said_later_can_change_to_any_slot_but_the_one_that_waits() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.owner("2026-12-25 12:46", Later);
    assert_eq!(others(&mavie, "2026-12-25 12:46"), [AfterWork]);
    // It is over, and the first step stands again.
    assert_eq!(others(&mavie, "2026-12-25 13:16"), []);

    mavie.owner("2026-12-25 12:47", pick(AfterWork));
    assert_eq!(mavie.situation("2026-12-25 12:47"), Planned(AfterWork));

    // No other is left, also where nobody answered.
    for picked in [Some(pick(AfterWork)), None] {
        let mut mavie = Mavie::new();
        picked.map(|picked| mavie.owner("2026-12-25 09:00", picked));
        mavie.owner("2026-12-25 18:46", Later);
        assert_eq!(others(&mavie, "2026-12-25 18:46"), []);
    }
}

#[test]
fn a_day_without_an_answer_takes_another_slot_also_at_its_first_step() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", pick(BeforeWork));
    let at = "2026-12-25 10:46";
    assert_eq!(mavie.situation(at), GetUp(BeforeWork));
    assert_eq!(mavie.screen(at).slot(), Some(BeforeWork));

    let picked = mavie.owner(at, pick(Lunch));

    assert_eq!(mavie.situation(at), Planned(Lunch));
    assert_eq!(mavie.screen(at).slot(), Some(Lunch));
    let nudges = mavie.nudges_of("2026-12-25", picked);
    let times: Vec<_> = nudges.iter().map(|(at, _)| at.as_str()).collect();
    assert_eq!(times, ["12:45", "12:55", "13:05", "13:15"]);
}

#[test]
fn a_slot_cannot_change_while_something_else_matters_more() {
    let at = "2026-12-25 10:00";
    let other_things = [
        answer(Skip),
        CheckIn(Movement),
        set_day("2026-12-25", Office),
    ];
    for action in other_things {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", pick(AfterWork));
        mavie.owner(at, action.clone());

        assert_eq!(others(&mavie, at), [], "after {action:?}");
    }
}

#[test]
fn only_a_question_in_the_morning_says_good_morning() {
    let mut mavie = Mavie::new();
    assert!(!says_good_morning(&mavie, "2026-12-25 04:59"));
    assert!(says_good_morning(&mavie, "2026-12-25 05:00"));
    assert!(says_good_morning(&mavie, "2026-12-25 11:59"));
    assert!(!says_good_morning(&mavie, "2026-12-25 12:00"));
    assert!(!says_good_morning(&mavie, "2026-12-24 09:00"));

    mavie.owner("2026-12-25 09:00", pick(Lunch));
    assert!(!says_good_morning(&mavie, "2026-12-25 09:00"));
}

/// The app looks again only then. Whatever changed at another time would come late.
#[test]
fn a_kept_screen_keeps_up_with_the_day_at_the_moments_the_app_looks_again() {
    let shown = |mavie: &Mavie, screen: &Screen, local_time: &str| {
        let now = mavie.now(local_time);
        (
            screen.situation(&now),
            screen.slots_left(&now),
            screen.slots_to_change_to(&now),
            screen.says_good_morning(&now),
            screen.slot_came(&now),
        )
    };
    let mornings: [&[Action]; 12] = [
        &[],
        &[pick(BeforeWork)],
        &[pick(Lunch)],
        &[pick(AfterWork)],
        &[answer(Skip)],
        &[set_day("2026-12-25", Office)],
        &[StartTestWeek, pick(Lunch), CheckIn(Movement)],
        &[pick(Lunch), SetOff],
        &[pick(Lunch), Rest],
        &[move_slot(AfterWork, "22:10")],
        &[move_slot(AfterWork, "20:10"), Later],
        &[move_slot(BeforeWork, "11:20"), move_slot(Lunch, "14:05")],
    ];
    // The Usual Slot is another one with the pick of an earlier day.
    let usual = [&[][..], &[pick(BeforeWork)]];
    for (earlier, morning) in usual.iter().flat_map(|it| mornings.map(|m| (it, m))) {
        let mut mavie = Mavie::new();
        for action in *earlier {
            mavie.owner("2026-12-22 09:00", action.clone());
        }
        for action in morning {
            mavie.owner("2026-12-25 04:00", action.clone());
        }
        let kept = mavie.screen("2026-12-25 04:00");
        let mut before = shown(&mavie, &kept, "2026-12-25 04:00");
        let mut look_again = kept.next_moment(&mavie.now("2026-12-25 04:00"));
        for minutes in 1..24 * 60 {
            let now = mavie.now("2026-12-25 04:00") + minutes.minutes();
            let local_time = now.strftime("%Y-%m-%d %H:%M").to_string();

            let by_itself = shown(&mavie, &kept, &local_time);

            let loaded = shown(&mavie, &mavie.screen(&local_time), &local_time);
            assert_eq!(by_itself, loaded, "{morning:?} at {local_time}");
            if by_itself != before {
                assert_eq!(look_again, now.timestamp(), "{morning:?} at {local_time}");
            }
            before = by_itself;
            look_again = kept.next_moment(&now);
        }
    }
}
