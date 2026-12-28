//! Once a day the owner says whether they ate in a way that did them good. Mavie asks at 22:00,
//! and the home does from 20:00 until the day ends.

use crate::common;

use common::{Mavie, ate};
use mavie_rules::{
    MealAnswer::{KindOf, No, Yes},
    MealView, Page, WayToMeals,
};

// The 25th of December 2026 is a Friday.

/// What the app shows for the question at that time, if it may be shown.
fn view(mavie: &Mavie, local_time: &str) -> Option<MealView> {
    let now = mavie.now(local_time);
    mavie.screen(local_time).meals(&now)
}

#[test]
fn the_home_asks_from_20_00_until_the_day_ends() {
    let mavie = Mavie::new();
    for (at, is_asked) in [
        ("2026-12-25 04:00", false),
        ("2026-12-25 12:00", false),
        ("2026-12-25 19:59", false),
        ("2026-12-25 20:00", true),
        ("2026-12-25 23:59", true),
        ("2026-12-26 03:59", true),
        ("2026-12-26 04:00", false),
    ] {
        let asked = is_asked.then_some(MealView::Question);
        assert_eq!(view(&mavie, at), asked, "at {at}");
    }
}

#[test]
fn yes_and_kind_of_both_count_and_no_is_thanked_for() {
    for (answer, early, late) in [
        (Yes, MealView::Counts, MealView::CountsAndGoodNight),
        (KindOf, MealView::Counts, MealView::CountsAndGoodNight),
        (No, MealView::Thanks, MealView::Thanks),
    ] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 20:30", ate("2026-12-25", answer));
        assert_eq!(view(&mavie, "2026-12-25 20:30"), Some(early));
        assert_eq!(view(&mavie, "2026-12-25 21:59"), Some(early));
        assert_eq!(view(&mavie, "2026-12-25 22:00"), Some(late));
        assert_eq!(view(&mavie, "2026-12-26 03:59"), Some(late));
    }
}

#[test]
fn the_open_question_takes_the_place_of_the_note_and_an_answer_gives_it_back() {
    let way = |mavie: &Mavie, at: &str| mavie.screen(at).way_to_meals(&mavie.now(at));
    let mut mavie = Mavie::new();
    assert_eq!(way(&mavie, "2026-12-25 19:59"), None);
    let open = way(&mavie, "2026-12-25 20:00").unwrap();
    assert_eq!(open, WayToMeals::Answer);
    assert!(open.replaces_note());

    // The home never tells one answer from another.
    for answer in [Yes, KindOf, No] {
        mavie.owner("2026-12-25 20:30", ate("2026-12-25", answer));
        for at in ["2026-12-25 20:30", "2026-12-26 03:59"] {
            let answered = way(&mavie, at).unwrap();
            assert_eq!(answered, WayToMeals::Change);
            assert!(!answered.replaces_note());
        }
    }
    assert_eq!(way(&mavie, "2026-12-26 04:00"), None);
}

#[test]
fn it_can_be_changed_until_the_day_ends_and_the_next_day_asks_anew() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 22:10", ate("2026-12-25", No));
    mavie.owner("2026-12-26 03:59", ate("2026-12-25", Yes));
    let counts = Some(MealView::CountsAndGoodNight);
    assert_eq!(view(&mavie, "2026-12-26 03:59"), counts);

    // Too late, and about another day.
    mavie.owner("2026-12-26 04:01", ate("2026-12-25", No));
    assert_eq!(view(&mavie, "2026-12-26 03:59"), counts);
    assert_eq!(view(&mavie, "2026-12-26 20:00"), Some(MealView::Question));
}

#[test]
fn travelling_back_to_the_day_before_finds_its_answer() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Asia/Tokyo");
    mavie.owner("2026-12-25 22:10", ate("2026-12-25", Yes));
    mavie.owner("2026-12-26 21:00", ate("2026-12-26", No));

    mavie.travel_to(common::SAO_PAULO);

    let good_night = Some(MealView::CountsAndGoodNight);
    assert_eq!(view(&mavie, "2026-12-25 22:00"), good_night);
}

#[test]
fn an_open_app_looks_again_when_what_it_asks_or_says_changes() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 20:30", ate("2026-12-25", Yes));
    for (from, to) in [
        ("2026-12-25 19:30", "2026-12-25 20:00"),
        ("2026-12-25 20:30", "2026-12-25 22:00"),
    ] {
        let next = mavie.screen(from).next_moment(&mavie.now(from));
        assert_eq!(next, mavie.now(to).timestamp(), "after {from}");
    }
}

#[test]
fn only_the_screen_of_that_day_proves_that_an_answer_was_lost() {
    let mut mavie = Mavie::new();
    let at = mavie.now("2026-12-25 21:00");
    let lacks = |mavie: &Mavie, when: &str| {
        let screen = mavie.screen(when);
        screen.lacks(&ate("2026-12-25", KindOf), &at)
    };
    assert!(lacks(&mavie, "2026-12-25 21:00"));
    mavie.owner("2026-12-25 21:00", ate("2026-12-25", No));
    assert!(lacks(&mavie, "2026-12-25 21:00"));
    mavie.owner("2026-12-25 21:00", ate("2026-12-25", KindOf));
    assert!(!lacks(&mavie, "2026-12-25 21:00"));
    assert!(!lacks(&mavie, "2026-12-26 21:00"));
}

#[test]
fn the_question_has_a_page_of_its_own() {
    assert_eq!(Page::at("/meals"), Page::Meals);
    assert_eq!(Page::Meals.path(), "/meals");
    // The service worker makes the address from this name.
    assert_eq!(serde_json::to_string(&Page::Meals).unwrap(), r#""meals""#);
}
