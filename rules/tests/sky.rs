//! The sky over the hill follows the time of day where the phone is.

use crate::common;

use common::{Mavie, SAO_PAULO};
use mavie_rules::{
    Sky::{self, Afternoon, Morning, Night, Sunset},
    sky,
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
