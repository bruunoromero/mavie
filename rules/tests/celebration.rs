//! Each check-in is celebrated in another way than the one before.

use crate::common;

use common::Mavie;
use jiff::{ToSpan, civil::date};
use mavie_rules::{
    Action::{self, CheckIn, UndoCheckIn},
    Celebration::{self, Birds, Dance, Fireflies, Leaves, Somersault},
    Habit::Movement,
};

use std::sync::LazyLock;

/// The owner does something, and the app gets the screen that follows.
fn celebrated(mavie: &mut Mavie, local_time: &str, action: Action) -> Option<Celebration> {
    mavie.owner(local_time, action.clone());
    let now = mavie.now(local_time);
    mavie.screen_at(&now).celebration(&action, &now, &now)
}

/// What the check-ins of `count` days in a row get, all at the same time of day.
fn daily(time: &str, count: i64) -> Vec<Celebration> {
    let mut mavie = Mavie::new();
    let days = (0..count).map(|day| date(2026, 12, 1) + day.days());
    days.map(|day| {
        let celebration = celebrated(&mut mavie, &format!("{day} {time}"), CheckIn(Movement));
        celebration.expect("every check-in is celebrated")
    })
    .collect()
}

static BY_DAY: LazyLock<Vec<Celebration>> = LazyLock::new(|| daily("11:00", 200));
static AT_NIGHT: LazyLock<Vec<Celebration>> = LazyLock::new(|| daily("22:00", 200));

#[test]
fn no_celebration_comes_twice_in_a_row() {
    for celebrations in [&*BY_DAY, &*AT_NIGHT] {
        assert!(celebrations.windows(2).all(|two| two[0] != two[1]));
    }
}

#[test]
fn every_celebration_comes_up() {
    for celebration in [Leaves, Dance, Birds, Somersault] {
        assert!(BY_DAY.contains(&celebration), "no {celebration:?} by day");
        assert!(
            AT_NIGHT.contains(&celebration),
            "no {celebration:?} at night"
        );
    }
    assert!(AT_NIGHT.contains(&Fireflies));
}

#[test]
fn fireflies_come_only_at_night() {
    for time in ["05:00", "14:00", "19:59"] {
        assert!(!daily(time, 60).contains(&Fireflies), "fireflies at {time}");
    }
    assert!(!BY_DAY.contains(&Fireflies));
    for time in ["20:00", "00:30", "04:59"] {
        assert!(
            daily(time, 60).contains(&Fireflies),
            "no fireflies at {time}"
        );
    }
}

#[test]
fn nobody_can_tell_which_celebration_is_next() {
    for celebration in [Leaves, Dance, Birds, Somersault] {
        let others = [Leaves, Dance, Birds, Somersault].map(|next| {
            next == celebration || BY_DAY.windows(2).any(|two| two == [celebration, next])
        });
        assert_eq!(others, [true; 4], "after {celebration:?}");
    }
}

#[test]
fn a_repeated_check_in_gets_the_same_celebration() {
    let mut mavie = Mavie::new();
    let first = celebrated(&mut mavie, "2026-12-24 19:59", CheckIn(Movement));
    assert!(first.is_some());

    let again = celebrated(&mut mavie, "2026-12-24 20:01", CheckIn(Movement));

    assert_eq!(again, first);
}

#[test]
fn undoing_is_quiet_and_the_next_check_in_gets_another_celebration() {
    let mut mavie = Mavie::new();
    let mut last = celebrated(&mut mavie, "2026-12-24 11:00", CheckIn(Movement));

    for minute in 10..40 {
        let undone = celebrated(
            &mut mavie,
            &format!("2026-12-24 12:{minute}"),
            UndoCheckIn(Movement),
        );
        assert_eq!(undone, None);
        let next = celebrated(
            &mut mavie,
            &format!("2026-12-24 13:{minute}"),
            CheckIn(Movement),
        );
        assert!(next.is_some());
        assert_ne!(next, last);
        last = next;
    }
}

#[test]
fn a_check_in_that_was_not_saved_is_not_celebrated() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-23 11:00", CheckIn(Movement));

    let tapped = mavie.now("2026-12-24 11:00");

    let after = mavie.screen("2026-12-24 11:00");
    assert_eq!(
        after.celebration(&CheckIn(Movement), &tapped, &tapped),
        None
    );
}

#[test]
fn a_check_in_is_not_celebrated_once_its_day_is_over() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 03:59:58", CheckIn(Movement));
    mavie.owner("2026-12-25 04:00:01", CheckIn(Movement));

    let tapped = mavie.now("2026-12-25 03:59:58");
    let now = mavie.now("2026-12-25 04:00:02");

    let next_day = mavie.screen("2026-12-25 04:00:02");
    assert_eq!(
        next_day.celebration(&CheckIn(Movement), &tapped, &now),
        None
    );
}

/// By then the owner has moved on, and only finds a happy Mavie.
#[test]
fn a_check_in_confirmed_much_later_is_not_celebrated() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));
    let tapped = mavie.now("2026-12-24 11:00");
    let confirmed = |local_time| {
        let screen = mavie.screen(local_time);
        screen.celebration(&CheckIn(Movement), &tapped, &mavie.now(local_time))
    };

    assert!(confirmed("2026-12-24 11:00:08").is_some());
    assert_eq!(confirmed("2026-12-24 11:01"), None);
    assert!(mavie.screen("2026-12-24 11:01").checked_in);
}

#[test]
fn the_screen_tells_how_today_was_celebrated_until_the_day_ends() {
    let mut mavie = Mavie::new();
    let celebration = celebrated(&mut mavie, "2026-12-24 11:00", CheckIn(Movement));
    assert!(celebration.is_some());

    let shown = |local_time| mavie.screen(local_time).todays_celebration();
    assert_eq!(shown("2026-12-24 11:01"), celebration);
    assert_eq!(shown("2026-12-25 03:59"), celebration);
    assert_eq!(shown("2026-12-25 04:00"), None);
}

#[test]
fn an_undone_check_in_leaves_nothing_celebrated() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));
    mavie.owner("2026-12-24 11:05", UndoCheckIn(Movement));

    let screen = mavie.screen("2026-12-24 11:06");
    assert_eq!(screen.todays_celebration(), None);
}
