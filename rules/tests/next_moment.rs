//! An app that stays open changes what it shows by itself, without asking the backend. It asks
//! when to look again.

use crate::common;

use common::Mavie;
use mavie_rules::next_moment;

#[test]
fn it_is_when_a_sky_a_slot_or_a_launch_sequence_begins() {
    let mavie = Mavie::new();
    let day = [
        "2026-12-25 05:00",
        "2026-12-25 10:45",
        "2026-12-25 11:00",
        "2026-12-25 12:00",
        "2026-12-25 12:45",
        "2026-12-25 13:00",
        "2026-12-25 17:30",
        "2026-12-25 18:45",
        "2026-12-25 19:00",
        "2026-12-25 20:00",
        "2026-12-26 05:00",
    ];
    for pair in day.windows(2) {
        let screen = mavie.screen(pair[0]);
        let next = screen.next_moment(&mavie.now(pair[0]));
        assert_eq!(next, mavie.now(pair[1]).timestamp(), "after {}", pair[0]);
    }
    let screen = mavie.screen("2026-12-25 10:59:59");
    let just_before = screen.next_moment(&mavie.now("2026-12-25 10:59:59"));
    assert_eq!(just_before, mavie.now("2026-12-25 11:00").timestamp());
}

#[test]
fn before_anything_is_loaded_only_the_skies_count() {
    let mavie = Mavie::new();
    let next = next_moment(&mavie.now("2026-12-25 12:00"));
    assert_eq!(next, mavie.now("2026-12-25 17:30").timestamp());
}

#[test]
fn it_comes_on_time_when_the_clocks_change_that_night() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Europe/Lisbon");

    let from = mavie.now("2027-03-27 23:00");

    // Six hours by the clock, but only five to wait.
    let wait = next_moment(&from).duration_since(from.timestamp());
    assert_eq!(wait.as_hours(), 5);
}
