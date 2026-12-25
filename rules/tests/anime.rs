//! Mavie remembers which anime the owner watches on the treadmill, and which episode is next.

mod common;

use common::Mavie;
use mavie_rules::{
    Action::{CheckIn, SetAnime},
    Anime,
    Habit::Movement,
    Page, Screen,
};

fn anime(name: &str, next_episode: u32) -> Anime {
    Anime {
        name: name.to_owned(),
        next_episode,
    }
}

/// What Mavie remembers once the owner said this.
fn remembered(said: Anime) -> Option<Anime> {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", SetAnime(said));
    mavie.screen("2026-12-24 09:00").anime
}

#[test]
fn it_is_remembered_from_day_to_day_until_it_is_changed() {
    let mut mavie = Mavie::new();
    assert_eq!(mavie.screen("2026-12-24 09:00").anime, None);

    mavie.owner("2026-12-24 09:00", SetAnime(anime("Frieren", 5)));
    mavie.owner("2026-12-25 13:00", CheckIn(Movement));
    let later = mavie.screen("2027-03-01 09:00").anime;
    assert_eq!(later, Some(anime("Frieren", 5)));

    mavie.owner("2027-03-01 09:00", SetAnime(anime("Haikyu", 1)));
    let changed = mavie.screen("2027-03-01 09:00").anime;
    assert_eq!(changed, Some(anime("Haikyu", 1)));
}

#[test]
fn a_repeated_request_for_the_next_episode_skips_none() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", SetAnime(anime("Frieren", 5)));
    let shown = mavie.screen("2026-12-24 09:00").anime.unwrap();

    for _ in 0..2 {
        mavie.owner("2026-12-24 09:01", SetAnime(shown.at_next_episode()));
    }

    let next = mavie.screen("2026-12-24 09:01").anime;
    assert_eq!(next, Some(anime("Frieren", 6)));
}

#[test]
fn what_the_owner_types_is_tidied() {
    let typed = Anime::typed("  Sousou \n no  Frieren ", " 12 ");
    assert_eq!(typed, Some(anime("Sousou no Frieren", 12)));
    // Whoever says nothing begins at the beginning.
    assert_eq!(Anime::typed("Frieren", ""), Some(anime("Frieren", 1)));
}

#[test]
fn nonsense_cannot_be_saved() {
    for (name, episode) in [
        ("", "1"),
        ("  \n", "1"),
        ("Frieren", "0"),
        ("Frieren", "-1"),
        ("Frieren", "1.5"),
        ("Frieren", "cinco"),
        ("Frieren", "10000"),
        ("Frieren", "99999999999999"),
    ] {
        assert_eq!(Anime::typed(name, episode), None, "{name:?}, {episode:?}");
    }

    for said in [anime(" ", 1), anime("Frieren", 0), anime("Frieren", 10_000)] {
        assert_eq!(remembered(said), None);
    }
    // Nor does it replace what was there.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", SetAnime(anime("Frieren", 9_999)));
    mavie.owner("2026-12-24 09:00", SetAnime(anime("", 3)));
    let kept = mavie.screen("2026-12-24 09:00").anime.unwrap();
    assert_eq!(kept, anime("Frieren", 9_999));
    assert_eq!(kept.at_next_episode(), kept);
}

#[test]
fn a_name_far_too_long_is_cut() {
    let long = "ã".repeat(500);
    let cut = Some(anime(&"ã".repeat(60), 1));
    assert_eq!(Anime::typed(&long, "1"), cut);
    assert_eq!(remembered(anime(&long, 1)), cut);

    let ends_in_a_blank = format!("{} b", "a".repeat(59));
    assert_eq!(
        remembered(anime(&ends_in_a_blank, 1)).unwrap().name.len(),
        59
    );
}

#[test]
fn a_fresh_screen_tells_whether_it_was_saved_on_any_day() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 09:00");
    let said = SetAnime(anime(" Frieren", 5));
    assert!(mavie.screen("2026-12-25 09:00").lacks(&said, &tapped));

    mavie.owner("2026-12-24 09:00", said.clone());

    assert!(!mavie.screen("2026-12-25 09:00").lacks(&said, &tapped));
    let next = SetAnime(anime("Frieren", 6));
    assert!(mavie.screen("2026-12-25 09:00").lacks(&next, &tapped));
}

#[test]
fn the_screen_of_an_older_backend_knows_none() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", SetAnime(anime("Frieren", 5)));
    let mut older = serde_json::to_value(mavie.screen("2026-12-24 09:00")).unwrap();
    older.as_object_mut().unwrap().remove("anime").unwrap();

    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.anime, None);
}

#[test]
fn it_has_a_page_of_its_own() {
    assert_eq!(Page::at("/anime"), Page::Anime);
}
