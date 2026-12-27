//! "Today is different": the rare answers, one tap behind the times.

mod common;

use common::{Mavie, answer, pick, set_day};
use mavie_rules::{
    Action::{self, CheckIn, Later, Rest, SetOff},
    Answer::Skip,
    DayKind::Office,
    DifferentDay::{self, AlreadyStarted, AtOffice, NotToday},
    Habit::Movement,
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Situation::{self, Comeback, Night, Planned, Question},
};

// The 25th is a Friday, a Home Day.

fn offered(mavie: &Mavie, at: &str) -> Vec<DifferentDay> {
    mavie.screen(at).different_days(&mavie.now(at))
}

fn after(actions: &[Action], at: &str) -> Mavie {
    let mut mavie = Mavie::new();
    for action in actions {
        mavie.owner(at, action.clone());
    }
    mavie
}

#[test]
fn it_is_there_when_mavie_asks_for_a_time_and_when_a_planned_one_changes() {
    let all = [NotToday, AtOffice, AlreadyStarted];
    let at = "2026-12-25 09:00";

    let asked = Mavie::new();
    assert_eq!(asked.situation(at), Question);
    assert_eq!(offered(&asked, at), all);

    let planned = after(&[pick(Lunch)], at);
    assert_eq!(planned.situation(at), Planned(Lunch));
    assert_eq!(offered(&planned, at), all);
}

#[test]
fn only_a_planned_time_can_be_changed_to_a_different_day() {
    let at = "2026-12-25 09:00";
    let choices = |mavie: &Mavie| mavie.screen(at).slots_to_change_to(&mavie.now(at));

    // The current time is among the choices, and leads back with a tap.
    let planned = after(&[pick(Lunch)], at);
    assert_eq!(choices(&planned), [BeforeWork, Lunch, AfterWork]);
    assert_eq!(planned.screen(at).slot(), Some(Lunch));
    assert_eq!(offered(&planned, at), [NotToday, AtOffice, AlreadyStarted]);

    // After a Later it isn't, so the one quiet action has to lead back.
    let later = after(&[pick(Lunch), SetOff, Later], at);
    assert_eq!(later.situation(at), Situation::Later);
    assert_eq!(choices(&later), [BeforeWork, AfterWork]);
    assert_eq!(offered(&later, at), []);
}

#[test]
fn a_comeback_offers_its_own_way_to_start() {
    // Three Home Days without a check-in.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", CheckIn(Movement));
    let at = "2026-12-29 09:00";

    assert_eq!(mavie.situation(at), Comeback);
    assert_eq!(offered(&mavie, at), [NotToday, AtOffice]);
}

#[test]
fn nothing_else_offers_it() {
    let at = "2026-12-25 09:00";
    let days = [
        vec![answer(Skip)],
        vec![Rest],
        vec![CheckIn(Movement)],
        vec![set_day("2026-12-25", Office)],
        vec![SetOff],
    ];
    for actions in days {
        assert_eq!(offered(&after(&actions, at), at), [], "after {actions:?}");
    }
    assert_eq!(Mavie::new().situation("2026-12-25 21:00"), Night);
    assert_eq!(offered(&Mavie::new(), "2026-12-25 21:00"), []);
    // The first step, and a Later without another time.
    let late = "2026-12-25 18:46";
    assert_eq!(offered(&after(&[pick(AfterWork)], late), late), []);
    assert_eq!(offered(&after(&[pick(AfterWork), Later], late), late), []);
}
