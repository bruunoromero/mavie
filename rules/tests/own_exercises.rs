//! Searching the list of exercises, and adding those of the owner's own to it.

use crate::common;

use common::Mavie;
use mavie_rules::{Action::CreateExercise, Exercise, ExerciseSearch, NewExercise};

const AT: &str = "2026-12-25 11:00";

/// Some of the words that the app has for the list. The others are looked for by their code names.
fn name(exercise: &Exercise) -> String {
    match exercise {
        Exercise::LegPress => "Leg press".to_owned(),
        Exercise::Lunge => "Avanço".to_owned(),
        Exercise::Superman => "Super-homem".to_owned(),
        Exercise::HipThrust => "Elevação pélvica".to_owned(),
        Exercise::MachineHipThrust => "Elevação pélvica na máquina".to_owned(),
        Exercise::Own(name) => name.clone(),
        other => format!("{other:?}"),
    }
}

fn own(name: &str) -> Exercise {
    Exercise::Own(name.to_owned())
}

fn create(mavie: &mut Mavie, name: &str) {
    mavie.owner(AT, CreateExercise(name.to_owned()));
}

fn search(mavie: &Mavie, typed: &str) -> Option<ExerciseSearch> {
    ExerciseSearch::new(typed, &mavie.screen(AT).own_exercises, name)
}

fn found(mavie: &Mavie, typed: &str) -> Vec<Exercise> {
    search(mavie, typed).unwrap().found
}

/// What the list offers to add.
fn offered(mavie: &Mavie, typed: &str) -> Option<NewExercise> {
    search(mavie, typed).unwrap().new
}

fn named(name: &str) -> Option<NewExercise> {
    Some(NewExercise::Named(name.to_owned()))
}

#[test]
fn the_search_minds_neither_accents_nor_capitals_nor_spaces() {
    let mavie = Mavie::new();
    let pelvic = [Exercise::HipThrust, Exercise::MachineHipThrust];
    for typed in [
        "elevacao pelvica",
        "ELEVAÇÃO PÉL",
        " pelvica ",
        "elevac\u{327}a\u{303}o  p",
    ] {
        assert_eq!(found(&mavie, typed), pelvic, "{typed:?}");
    }
    assert_eq!(found(&mavie, "avanco"), [Exercise::Lunge]);
    assert_eq!(found(&mavie, "legpress"), [Exercise::LegPress]);
    assert_eq!(found(&mavie, "super homem"), [Exercise::Superman]);
    // Nothing typed is no search.
    for typed in ["", "  ", " - "] {
        assert!(search(&mavie, typed).is_none(), "{typed:?}");
    }
}

#[test]
fn a_name_that_nothing_has_can_be_added_just_as_it_was_typed() {
    let mut mavie = Mavie::new();
    assert_eq!(found(&mavie, "Remada cavalinho"), []);
    assert_eq!(
        offered(&mavie, " Remada cavalinho "),
        named("Remada cavalinho")
    );
    // Also where it is a part of others, but not where one is called that.
    assert_eq!(offered(&mavie, "Elevação"), named("Elevação"));
    assert_eq!(offered(&mavie, "elevacao pelvica"), None);

    create(&mut mavie, " Remada cavalinho ");
    create(&mut mavie, "Gêmeos no degrau");
    // The newest first, for good.
    let screen = mavie.screen("2027-03-01 11:00");
    let both = [own("Gêmeos no degrau"), own("Remada cavalinho")];
    assert_eq!(screen.own_exercises, both);
    assert_eq!(found(&mavie, "CAVALINHO"), [own("Remada cavalinho")]);
    assert_eq!(offered(&mavie, "remada cavalinho"), None);
}

#[test]
fn the_same_name_makes_no_second_one_and_the_screen_tells_whether_it_was_saved() {
    let mut mavie = Mavie::new();
    let first = CreateExercise("Remada Gêmea".to_owned());
    let tapped = mavie.now(AT);
    assert!(mavie.screen(AT).lacks(&first, &tapped));
    assert_eq!(mavie.screen(AT).own_exercise("Remada Gêmea"), None);

    mavie.owner(AT, first.clone());
    for again in [
        "Remada Gêmea",
        "remada gemea",
        "REMADA  GÊMEA ",
        "Remadagêmea",
    ] {
        create(&mut mavie, again);
        let screen = mavie.screen(AT);
        assert_eq!(screen.own_exercises, [own("Remada Gêmea")]);
        // Whoever typed it another way gets the one that is there.
        assert_eq!(screen.own_exercise(again), Some(&own("Remada Gêmea")));
        assert!(!screen.lacks(&CreateExercise(again.to_owned()), &tapped));
    }
}

#[test]
fn a_name_can_be_as_long_as_60_letters_and_is_never_cut() {
    let mut mavie = Mavie::new();
    let longest = "ã".repeat(60);
    let too_long = "é".repeat(61);
    assert_eq!(offered(&mavie, &longest), named(&longest));
    assert_eq!(offered(&mavie, &too_long), Some(NewExercise::TooLong));

    for refused in [too_long.as_str(), "", "  ", "-"] {
        create(&mut mavie, refused);
        let action = CreateExercise(refused.to_owned());
        assert!(mavie.screen(AT).lacks(&action, &mavie.now(AT)));
    }
    create(&mut mavie, &longest);
    assert_eq!(mavie.screen(AT).own_exercises, [own(&longest)]);
}

#[test]
fn only_what_finds_nothing_could_be_a_name_that_would_be_lost() {
    let mavie = Mavie::new();
    assert!(!search(&mavie, "eleva").unwrap().finds_nothing());
    assert!(search(&mavie, "Remada cavalinho").unwrap().finds_nothing());
    assert!(search(&mavie, &"é".repeat(61)).unwrap().finds_nothing());
}
