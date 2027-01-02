//! Whole days with the app, from one thing that matters to the next. Whatever the owner does and
//! whatever time it gets, exactly one of them is shown.

use crate::common;

use common::{Mavie, clock, free, move_to};
use jiff::ToSpan;
use mavie_rules::{
    Action::{self, CheckIn, Later, Skip, TakeBackSkip, UndoCheckIn},
    Habit::Movement,
    Screen, Setting,
    Situation::{self, FreeDay, GetUp, Moved, Night, Planned, Skipped},
};

/// What is shown right after the owner did something.
fn after(mavie: &mut Mavie, local_time: &str, action: Action) -> Situation {
    mavie.owner(local_time, action);
    mavie.situation(local_time)
}

// The 24th is a Thursday, a free day. The 25th and the 26th are Movement Days.

#[test]
fn a_day_that_goes_as_planned() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.situation("2026-12-25 04:00"), Night);
    assert_eq!(mavie.situation("2026-12-25 05:00"), Planned(clock("19:00")));

    let planned = after(
        &mut mavie,
        "2026-12-25 09:00",
        move_to("2026-12-25", "13:00"),
    );
    assert_eq!(planned, Planned(clock("13:00")));
    assert_eq!(mavie.situation("2026-12-25 13:00"), GetUp);

    let started = after(&mut mavie, "2026-12-25 13:10", CheckIn(Movement));
    assert_eq!(started, Moved);
    assert_eq!(mavie.situation("2026-12-25 22:00"), Moved);
    assert_eq!(mavie.situation("2026-12-26 03:59"), Moved);

    // The day after starts from nothing.
    assert_eq!(mavie.situation("2026-12-26 04:00"), Night);
    assert_eq!(mavie.situation("2026-12-26 05:00"), Planned(clock("19:00")));
}

#[test]
fn a_day_nobody_touches_never_runs_out_of_a_next_thing() {
    let mavie = Mavie::new();

    assert_eq!(mavie.situation("2026-12-25 18:44"), Planned(clock("19:00")));
    assert_eq!(mavie.situation("2026-12-25 18:45"), GetUp);
    assert_eq!(mavie.situation("2026-12-25 20:00"), Night);
}

#[test]
fn a_late_start_still_counts() {
    let mut mavie = Mavie::new();
    let at_the_last_minute = after(&mut mavie, "2026-12-25 19:30", CheckIn(Movement));
    assert_eq!(at_the_last_minute, Moved);
    let undone = after(&mut mavie, "2026-12-25 19:31", UndoCheckIn(Movement));
    assert_eq!(undone, GetUp);

    let after_midnight = after(&mut mavie, "2026-12-26 01:00", CheckIn(Movement));
    assert_eq!(after_midnight, Moved);
    let undone = after(&mut mavie, "2026-12-26 01:01", UndoCheckIn(Movement));
    assert_eq!(undone, Night);
}

#[test]
fn a_time_that_came_can_be_moved_skipped_started_or_left() {
    let came = || {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
        assert_eq!(mavie.situation("2026-12-25 14:00"), GetUp);
        mavie
    };
    let at = "2026-12-25 14:00";
    let later = move_to("2026-12-25", "19:00");
    assert_eq!(after(&mut came(), at, later), Planned(clock("19:00")));
    assert_eq!(after(&mut came(), at, CheckIn(Movement)), Moved);

    let mut mavie = came();
    assert_eq!(after(&mut mavie, at, Skip), Skipped);
    assert_eq!(after(&mut mavie, at, TakeBackSkip), GetUp);

    let mut mavie = came();
    let freed = after(&mut mavie, at, free("2026-12-25"));
    assert_eq!(freed, FreeDay);
    let home = after(&mut mavie, at, move_to("2026-12-25", "19:00"));
    assert_eq!(home, Planned(clock("19:00")));

    assert_eq!(came().situation("2026-12-25 20:00"), Night);
}

#[test]
fn a_skipped_day_stays_quiet_until_the_owner_wants_otherwise() {
    let skipped = || {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", Skip);
        mavie
    };
    let mut mavie = skipped();
    assert_eq!(mavie.situation("2026-12-25 11:00"), Skipped);
    assert_eq!(mavie.situation("2026-12-25 19:59"), Skipped);
    assert_eq!(mavie.situation("2026-12-25 20:00"), Night);
    assert_eq!(mavie.situation("2026-12-26 05:00"), Planned(clock("19:00")));

    let started = after(&mut mavie, "2026-12-25 15:00", CheckIn(Movement));
    assert_eq!(started, Moved);

    let mut mavie = skipped();
    let freed = after(&mut mavie, "2026-12-25 10:00", free("2026-12-25"));
    assert_eq!(freed, FreeDay);
    let home = after(
        &mut mavie,
        "2026-12-25 10:01",
        move_to("2026-12-25", "19:00"),
    );
    assert_eq!(home, Planned(clock("19:00")));
    after(&mut mavie, "2026-12-25 10:02", Skip);
    let taken_back = after(&mut mavie, "2026-12-25 19:10", TakeBackSkip);
    assert_eq!(taken_back, GetUp);
}

#[test]
fn a_free_day_asks_for_nothing_but_takes_a_start() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.situation("2026-12-24 04:59"), Night);
    assert_eq!(mavie.situation("2026-12-24 05:00"), FreeDay);
    assert_eq!(mavie.situation("2026-12-24 19:59"), FreeDay);
    assert_eq!(mavie.situation("2026-12-24 20:00"), Night);
    assert_eq!(mavie.situation("2026-12-25 05:00"), Planned(clock("19:00")));

    let started = after(&mut mavie, "2026-12-24 12:00", CheckIn(Movement));
    assert_eq!(started, Moved);
    let undone = after(&mut mavie, "2026-12-24 12:01", UndoCheckIn(Movement));
    assert_eq!(undone, FreeDay);
}

#[test]
fn a_free_day_takes_a_time() {
    let home_at = |local_time: &str| {
        let mut mavie = Mavie::new();
        after(&mut mavie, local_time, move_to("2026-12-24", "19:00"))
    };

    assert_eq!(home_at("2026-12-24 15:00"), Planned(clock("19:00")));
    // It was still ahead when the owner tapped it.
    assert_eq!(home_at("2026-12-24 19:01"), GetUp);
    assert_eq!(home_at("2026-12-24 21:00"), Night);
}

#[test]
fn a_day_can_still_become_free_after_its_time() {
    let mut mavie = Mavie::new();

    let freed = after(&mut mavie, "2026-12-25 19:15", free("2026-12-25"));

    assert_eq!(freed, FreeDay);
}

#[test]
fn undoing_a_start_finds_what_the_time_made_of_the_plan() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    mavie.owner("2026-12-25 12:00", CheckIn(Movement));

    let undone = after(&mut mavie, "2026-12-25 13:05", UndoCheckIn(Movement));

    assert_eq!(undone, GetUp);
}

/// The app looks again only then. Whatever changed at another time would come late.
#[test]
fn a_kept_screen_keeps_up_with_the_day_at_the_moments_the_app_looks_again() {
    let shown = |screen: &Screen, now: &jiff::Zoned| {
        let picks = screen.situation(now) == FreeDay || screen.can_change_today(now);
        (
            screen.situation(now),
            screen.can_change_today(now),
            picks && screen.suggested_time(screen.day, now).is_some(),
            screen.time_came(now),
        )
    };
    let day = "2026-12-25";
    let silent_early = Action::Set(Setting::SilentFrom(clock("19:20")));
    let mornings: [&[Action]; 9] = [
        &[],
        &[move_to(day, "11:00")],
        &[move_to(day, "13:00"), CheckIn(Movement)],
        &[move_to(day, "13:00"), Later],
        &[Skip],
        &[free(day)],
        &[move_to(day, "22:10")],
        &[move_to(day, "20:10"), Later],
        &[silent_early, free(day)],
    ];
    for morning in mornings {
        let mut mavie = Mavie::new();
        for action in morning {
            mavie.owner("2026-12-25 04:00", action.clone());
        }
        let start = mavie.now("2026-12-25 04:00");
        let kept = mavie.screen_at(&start);
        let mut before = shown(&kept, &start);
        let mut look_again = kept.next_moment(&start);
        for minutes in 1..24 * 60 {
            let now = &start + minutes.minutes();
            let by_itself = shown(&kept, &now);
            let loaded = shown(&mavie.screen_at(&now), &now);
            assert_eq!(by_itself, loaded, "{morning:?} at {now}");
            if by_itself != before {
                assert_eq!(look_again, now.timestamp(), "{morning:?} at {now}");
            }
            before = by_itself;
            look_again = kept.next_moment(&now);
        }
    }
}

#[test]
fn what_is_different_today_is_offered_before_it_is_time() {
    let offers = |mavie: &Mavie, at: &str| {
        let now = mavie.now(&format!("2026-12-25 {at}"));
        mavie.screen_at(&now).can_change_today(&now)
    };
    let mut mavie = Mavie::new();
    assert!(offers(&mavie, "09:00"));
    assert!(!offers(&mavie, "18:45"));
    mavie.owner("2026-12-25 18:46", Later);
    assert!(offers(&mavie, "18:46"));
    mavie.owner("2026-12-25 18:47", Skip);
    assert!(!offers(&mavie, "18:47"));

    let mut mavie = Mavie::new();
    mavie.event("2026-12-18 09:00", mavie_rules::Event::AlarmFired);
    assert_eq!(mavie.situation("2026-12-25 09:00"), Situation::Comeback);
    assert!(offers(&mavie, "09:00"));
}
