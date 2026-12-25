//! The hill has a flower for each day of this week that the owner moved.

mod common;

use common::{Mavie, SAO_PAULO};
use mavie_rules::{
    Action::{CheckIn, UndoCheckIn},
    Habit::Movement,
    InBloom::{self, More, Open, Target},
    Screen,
};

/// The hill from the first place to the last: `*` is in bloom and `.` is a bud.
fn hill(screen: &Screen) -> String {
    let places = screen.flowers().into_iter();
    places
        .map(|blooms| if blooms { '*' } else { '.' })
        .collect()
}

// 2026-12-21 is a Monday.

#[test]
fn a_flower_blooms_for_each_day_with_a_check_in() {
    let mut mavie = Mavie::new();
    assert_eq!(hill(&mavie.screen("2026-12-21 08:00")), "...");

    mavie.owner("2026-12-21 11:00", CheckIn(Movement));
    assert_eq!(hill(&mavie.screen("2026-12-21 11:00")), "*..");
    mavie.owner("2026-12-23 11:00", CheckIn(Movement));

    assert_eq!(hill(&mavie.screen("2026-12-23 11:00")), "**.");
}

#[test]
fn several_check_ins_on_one_day_are_one_flower() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-21 11:00", CheckIn(Movement));
    mavie.owner("2026-12-21 19:00", CheckIn(Movement));
    // Still the same day.
    mavie.owner("2026-12-22 01:00", CheckIn(Movement));

    assert_eq!(hill(&mavie.screen("2026-12-22 01:00")), "*..");
}

#[test]
fn moving_every_day_fills_seven_places() {
    let mut mavie = Mavie::new();
    let mut hills = Vec::new();
    for day in 21..=27 {
        let noon = format!("2026-12-{day} 12:00");
        mavie.owner(&noon, CheckIn(Movement));
        hills.push(hill(&mavie.screen(&noon)));
    }

    assert_eq!(
        hills,
        ["*..", "**.", "***", "****", "*****", "******", "*******"]
    );
}

#[test]
fn an_undone_check_in_turns_its_flower_back_into_a_bud() {
    let mut mavie = Mavie::new();
    for day in 21..=24 {
        mavie.owner(&format!("2026-12-{day} 11:00"), CheckIn(Movement));
    }

    mavie.owner("2026-12-24 11:01", UndoCheckIn(Movement));
    // The place stays, although it is more than the three that are always there.
    assert_eq!(hill(&mavie.screen("2026-12-24 11:01")), "***.");

    mavie.owner("2026-12-24 11:02", CheckIn(Movement));
    assert_eq!(hill(&mavie.screen("2026-12-24 11:02")), "****");
}

#[test]
fn fresh_buds_wait_when_monday_starts_at_four() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-26 11:00", CheckIn(Movement));
    mavie.owner("2026-12-28 03:59", CheckIn(Movement));
    assert_eq!(hill(&mavie.screen("2026-12-28 03:59")), "**.");

    assert_eq!(hill(&mavie.screen("2026-12-28 04:00")), "...");
}

#[test]
fn the_week_goes_on_into_the_new_year() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-31 11:00", CheckIn(Movement));
    mavie.owner("2027-01-01 11:00", CheckIn(Movement));

    assert_eq!(hill(&mavie.screen("2027-01-03 11:00")), "**.");
    assert_eq!(hill(&mavie.screen("2027-01-04 11:00")), "...");
}

#[test]
fn the_hill_looks_the_same_however_many_days_went_by_without_moving() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-21 11:00", CheckIn(Movement));

    let next_day = hill(&mavie.screen("2026-12-22 11:00"));

    assert_eq!(hill(&mavie.screen("2026-12-27 11:00")), next_day);
}

#[test]
fn the_week_is_the_one_where_the_phone_is() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-27 21:00", CheckIn(Movement));

    // The same moment is already Monday morning in Tokyo.
    mavie.travel_to("Asia/Tokyo");
    assert_eq!(hill(&mavie.screen("2026-12-28 09:00")), "...");

    mavie.travel_to(SAO_PAULO);
    assert_eq!(hill(&mavie.screen("2026-12-27 21:30")), "*..");
}

#[test]
fn check_ins_from_before_there_were_flowers_bloom_too() {
    // Stored by the version before this one.
    let mavie = Mavie::stored(
        r#"{"check_ins":[{"habit":"movement","day":"2026-12-20"},{"habit":"movement","day":"2026-12-22"},{"habit":"movement","day":"2026-12-24"}],"test_weeks":{"running":null,"pushes":[]},"fuel":[],"phone":null}"#,
    );

    assert_eq!(hill(&mavie.screen("2026-12-24 11:00")), "**.");
}

#[test]
fn the_app_reads_the_screen_of_a_backend_from_before_there_were_flowers() {
    let screen: Screen = serde_json::from_str(
        r#"{"day":"2026-12-24","habit":"movement","checked_in":false,"test_week_ends":null,"test_logs":[],"pushes_broken":false,"fuel":[]}"#,
    )
    .unwrap();

    assert_eq!(hill(&screen), "...");
}

#[test]
fn each_flower_that_opens_has_words_of_its_own() {
    let mut mavie = Mavie::new();
    let mut opened = Vec::new();
    for day in 21..=25 {
        let noon = format!("2026-12-{day} 12:00");
        mavie.owner(&noon, CheckIn(Movement));
        // Another one that day opens no other flower.
        mavie.owner(&noon, CheckIn(Movement));
        opened.push(mavie.screen(&noon).opened_today().unwrap());
    }

    assert_eq!(opened, [Open(1), Open(2), Target(3), More(3), More(3)]);
}

#[test]
fn the_words_for_the_day_go_with_its_check_in_but_the_flowers_before_stay() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-21 12:00", CheckIn(Movement));
    mavie.owner("2026-12-24 12:00", CheckIn(Movement));
    mavie.owner("2026-12-24 12:01", UndoCheckIn(Movement));

    let undone = mavie.screen("2026-12-24 12:01");
    assert_eq!(undone.opened_today(), None);
    assert_eq!(undone.in_bloom(), Open(1));

    // The first flower of a new week is the first one again.
    assert_eq!(
        mavie.screen("2026-12-28 12:00").in_bloom(),
        InBloom::None(3)
    );
    mavie.owner("2026-12-28 12:00", CheckIn(Movement));
    assert_eq!(
        mavie.screen("2026-12-28 12:00").opened_today(),
        Some(Open(1))
    );
}

#[test]
fn a_start_whose_flower_is_not_known_has_no_words_for_it() {
    // From a backend from before there were flowers.
    let screen: Screen = serde_json::from_str(
        r#"{"day":"2026-12-24","habit":"movement","checked_in":true,"test_week_ends":null,"test_logs":[],"pushes_broken":false,"fuel":[]}"#,
    )
    .unwrap();

    assert_eq!(screen.opened_today(), None);
}
