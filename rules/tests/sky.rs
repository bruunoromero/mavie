//! The sky over the hill follows the time of day where the phone is.

mod common;

use common::{Mavie, SAO_PAULO};
use mavie_rules::{
    Sky::{self, Afternoon, Morning, Night, Sunset},
    next_sky, sky,
};

fn sky_at(local_time: &str) -> Sky {
    sky(&Mavie::new().now(local_time))
}

#[test]
fn each_sky_begins_at_its_time() {
    assert_eq!(sky_at("2026-12-24 04:59:59"), Night);
    assert_eq!(sky_at("2026-12-24 05:00"), Morning);
    assert_eq!(sky_at("2026-12-24 11:59:59"), Morning);
    assert_eq!(sky_at("2026-12-24 12:00"), Afternoon);
    assert_eq!(sky_at("2026-12-24 17:29:59"), Afternoon);
    assert_eq!(sky_at("2026-12-24 17:30"), Sunset);
    assert_eq!(sky_at("2026-12-24 19:59:59"), Sunset);
    assert_eq!(sky_at("2026-12-24 20:00"), Night);
}

#[test]
fn the_sky_follows_the_phone_when_the_owner_travels() {
    let mut mavie = Mavie::new();
    assert_eq!(sky(&mavie.now("2026-12-24 21:00")), Night);

    // The same moment.
    mavie.travel_to("Asia/Tokyo");
    assert_eq!(sky(&mavie.now("2026-12-25 09:00")), Morning);
    mavie.travel_to("Europe/Lisbon");
    assert_eq!(sky(&mavie.now("2026-12-25 00:00")), Night);
    mavie.travel_to("America/Los_Angeles");
    assert_eq!(sky(&mavie.now("2026-12-24 16:00")), Afternoon);

    mavie.travel_to(SAO_PAULO);
    assert_eq!(sky(&mavie.now("2026-12-25 06:00")), Morning);
}

#[test]
fn the_app_knows_when_to_change_the_sky() {
    let mavie = Mavie::new();
    let changes = |from: &str, at: &str| {
        assert_eq!(next_sky(&mavie.now(from)), mavie.now(at).timestamp());
    };

    changes("2026-12-24 04:59:59", "2026-12-24 05:00");
    changes("2026-12-24 05:00", "2026-12-24 12:00");
    changes("2026-12-24 12:00", "2026-12-24 17:30");
    changes("2026-12-24 17:30", "2026-12-24 20:00");
    changes("2026-12-24 20:00", "2026-12-25 05:00");
    changes("2026-12-25 00:30", "2026-12-25 05:00");
}

#[test]
fn the_next_sky_comes_on_time_when_the_clocks_change_that_night() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Europe/Lisbon");

    let from = mavie.now("2027-03-27 23:00");

    // Six hours by the clock, but only five to wait.
    let wait = next_sky(&from).duration_since(from.timestamp());
    assert_eq!(wait.as_hours(), 5);
}
