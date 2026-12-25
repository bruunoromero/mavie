//! On Home Days Mavie asks for Movement and on Office Days not. The owner can flip any day of
//! the coming week.

mod common;

use common::{Mavie, SAO_PAULO};
use jiff::civil::Weekday;
use mavie_rules::{
    Action::{self, SetDay},
    DayKind::{self, Home, Office},
};

fn kinds(mavie: &Mavie, local_time: &str) -> Vec<(Weekday, DayKind)> {
    let days = mavie.screen(local_time).days;
    days.iter().map(|it| (it.day.weekday(), it.kind)).collect()
}

fn today(mavie: &Mavie, local_time: &str) -> DayKind {
    kinds(mavie, local_time)[0].1
}

fn flip(day: &str, kind: DayKind) -> Action {
    let day = day.parse().unwrap();
    SetDay { day, kind }
}

#[test]
fn four_days_of_the_week_are_home_days() {
    let mavie = Mavie::new();

    // The 24th is a Thursday.
    assert_eq!(
        kinds(&mavie, "2026-12-24 11:00"),
        [
            (Weekday::Thursday, Office),
            (Weekday::Friday, Home),
            (Weekday::Saturday, Home),
            (Weekday::Sunday, Home),
            (Weekday::Monday, Office),
            (Weekday::Tuesday, Home),
            (Weekday::Wednesday, Office),
        ]
    );
}

#[test]
fn flipping_a_day_changes_neither_other_days_nor_the_week_after() {
    let mut mavie = Mavie::new();
    let before = kinds(&mavie, "2026-12-24 11:00");

    // Friday is a Home Day, and the owner goes to the office for once.
    mavie.owner("2026-12-24 11:00", flip("2026-12-25", Office));

    let after = kinds(&mavie, "2026-12-24 11:00");
    assert_eq!(after[1], (Weekday::Friday, Office));
    assert_eq!(after[0], before[0]);
    assert_eq!(after[2..], before[2..]);
    assert_eq!(today(&mavie, "2026-12-25 11:00"), Office);
    assert_eq!(today(&mavie, "2027-01-01 11:00"), Home);
}

#[test]
fn a_flip_can_be_repeated_and_taken_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:00", flip("2026-12-25", Office));
    mavie.owner("2026-12-25 11:00", flip("2026-12-25", Office));
    assert_eq!(today(&mavie, "2026-12-25 11:00"), Office);

    mavie.owner("2026-12-25 11:01", flip("2026-12-25", Home));

    assert_eq!(today(&mavie, "2026-12-25 11:01"), Home);
}

#[test]
fn a_flip_lasts_from_four_to_four() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 00:30", flip("2026-12-24", Home));

    assert_eq!(today(&mavie, "2026-12-24 04:00"), Home);
    assert_eq!(today(&mavie, "2026-12-25 03:59"), Home);

    mavie.owner("2026-12-25 03:59", flip("2026-12-25", Office));
    assert_eq!(today(&mavie, "2026-12-25 03:59"), Home);
    assert_eq!(today(&mavie, "2026-12-25 04:00"), Office);
}

#[test]
fn only_today_and_the_next_six_days_can_be_flipped() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 04:00", flip("2026-12-24", Home));
    mavie.owner("2026-12-25 04:00", flip("2026-12-31", Home));
    mavie.owner("2026-12-25 04:00", flip("2027-01-01", Office));

    assert_eq!(today(&mavie, "2026-12-24 11:00"), Office);
    assert_eq!(today(&mavie, "2026-12-31 11:00"), Home);
    assert_eq!(today(&mavie, "2027-01-01 11:00"), Home);
}

#[test]
fn today_is_the_day_where_the_owner_is_now() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 21:00", flip("2026-12-24", Home));
    mavie.owner("2026-12-24 21:00", flip("2026-12-25", Office));

    // The same moment is already Friday morning in Tokyo.
    mavie.travel_to("Asia/Tokyo");
    assert_eq!(
        kinds(&mavie, "2026-12-25 09:00")[0],
        (Weekday::Friday, Office)
    );
    mavie.owner("2026-12-25 09:00", flip("2026-12-25", Home));

    mavie.travel_to(SAO_PAULO);
    assert_eq!(
        kinds(&mavie, "2026-12-24 21:30")[0],
        (Weekday::Thursday, Home)
    );
    assert_eq!(today(&mavie, "2026-12-25 11:00"), Home);
}

#[test]
fn a_fresh_screen_tells_whether_a_lost_flip_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");
    let tuesday = flip("2026-12-29", Office);
    assert!(mavie.screen("2026-12-24 11:01").lacks(&tuesday, &tapped));

    mavie.owner("2026-12-24 11:00", tuesday.clone());

    let after = mavie.screen("2026-12-24 11:01");
    assert!(!after.lacks(&tuesday, &tapped));
    assert!(after.lacks(&flip("2026-12-29", Home), &tapped));
    // It is about Tuesday, so that a new day has begun doesn't matter.
    assert!(!mavie.screen("2026-12-25 04:00").lacks(&tuesday, &tapped));
    assert!(
        mavie
            .screen("2026-12-25 04:00")
            .lacks(&flip("2026-12-29", Home), &tapped)
    );
}

#[test]
fn a_day_that_can_no_longer_be_flipped_proves_nothing() {
    let mavie = Mavie::new();
    let tapped = mavie.now("2026-12-25 03:59");

    let next_day = mavie.screen("2026-12-25 04:00");

    assert!(!next_day.lacks(&flip("2026-12-24", Home), &tapped));
}
