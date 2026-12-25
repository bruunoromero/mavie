//! "I'm not feeling well" ends the day kindly, and forgets nothing the owner may come back to.

mod common;

use common::{Mavie, answer, pick, set_day};
use mavie_rules::{
    Action::{self, CheckIn, NotWell, SetOff, TakeBackSkip, UndoCheckIn},
    Answer::{self, Skip},
    DayKind::{Home, Office},
    Event::AlarmFired,
    Habit::Movement,
    Mood,
    MovementSlot::{AfterWork, Lunch},
    Screen, Situation,
    Situation::{GetUp, OfficeDay, OnTheWay, Planned, Question, Resting, Skipped, Started},
};

// The 25th is a Friday, a Home Day.

/// Mavie at 13:10 on that day, at the first step for lunch.
fn at_the_first_step() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie
}

/// The same, at the second step.
fn on_the_way() -> Mavie {
    let mut mavie = at_the_first_step();
    mavie.owner("2026-12-25 13:00", SetOff);
    mavie
}

/// What is shown once the owner did all this.
fn after(mut mavie: Mavie, actions: &[Action]) -> Situation {
    for action in actions {
        mavie.owner("2026-12-25 13:10", action.clone());
    }
    mavie.situation("2026-12-25 13:10")
}

#[test]
fn the_rest_of_the_day_is_for_resting_from_either_step() {
    for mut mavie in [at_the_first_step(), on_the_way(), Mavie::new()] {
        mavie.owner("2026-12-25 13:10", NotWell);

        for later in ["2026-12-25 13:10", "2026-12-25 19:00", "2026-12-26 03:59"] {
            assert_eq!(mavie.situation(later), Resting, "at {later}");
        }
        assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
    }
}

#[test]
fn it_is_a_conscious_skip() {
    let mut mavie = on_the_way();
    mavie.owner("2026-12-25 13:10", NotWell);

    // That is also what an app reads that knows no more than this.
    let answer = mavie.screen("2026-12-25 13:10").answer;
    assert_eq!(answer, Some(Skip));
}

#[test]
fn taking_it_back_leads_to_where_the_owner_was() {
    let there_and_back = [NotWell, TakeBackSkip];

    assert_eq!(after(at_the_first_step(), &there_and_back), GetUp(Lunch));
    assert_eq!(after(on_the_way(), &there_and_back), OnTheWay);

    // Also where nobody answered the question.
    let mut unanswered = Mavie::new();
    unanswered.owner("2026-12-25 18:50", NotWell);
    unanswered.owner("2026-12-25 18:51", TakeBackSkip);
    assert_eq!(unanswered.situation("2026-12-25 18:51"), GetUp(AfterWork));
    assert_eq!(unanswered.screen("2026-12-25 18:51").answer, None);
}

#[test]
fn whatever_says_that_the_owner_moves_after_all_ends_it() {
    // From another device, whose screen is older.
    assert_eq!(after(at_the_first_step(), &[NotWell, SetOff]), OnTheWay);
    assert_eq!(after(on_the_way(), &[NotWell, SetOff]), OnTheWay);
    assert_eq!(
        after(on_the_way(), &[NotWell, pick(AfterWork)]),
        Planned(AfterWork)
    );
    assert_eq!(after(on_the_way(), &[NotWell, pick(Lunch)]), OnTheWay);

    let started = [NotWell, CheckIn(Movement)];
    assert_eq!(after(on_the_way(), &started), Started);
    let undone = [NotWell, CheckIn(Movement), UndoCheckIn(Movement)];
    assert_eq!(after(on_the_way(), &undone), OnTheWay);
}

#[test]
fn not_today_and_not_feeling_well_are_one_skip_the_last_one_said() {
    assert_eq!(after(on_the_way(), &[NotWell, answer(Skip)]), Skipped);
    assert_eq!(after(on_the_way(), &[answer(Skip), NotWell]), Resting);

    // One tap takes back both.
    let both = [answer(Skip), NotWell, TakeBackSkip];
    assert_eq!(after(on_the_way(), &both), Question);
}

#[test]
fn repeated_requests_change_nothing() {
    assert_eq!(after(on_the_way(), &[NotWell, NotWell]), Resting);
    let taken_back_twice = [NotWell, NotWell, TakeBackSkip, TakeBackSkip];
    assert_eq!(after(on_the_way(), &taken_back_twice), OnTheWay);
}

#[test]
fn an_office_day_only_matters_more() {
    let office = set_day("2026-12-25", Office);
    let home = set_day("2026-12-25", Home);

    assert_eq!(after(on_the_way(), &[NotWell, office.clone()]), OfficeDay);
    assert_eq!(after(on_the_way(), &[NotWell, office, home]), Resting);
}

#[test]
fn it_belongs_to_its_day_wherever_the_phone_is() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 18:50", NotWell);

    // The same evening, but already the next day there.
    mavie.travel_to("Asia/Tokyo");

    assert_eq!(mavie.situation("2026-12-26 07:00"), Question);
}

#[test]
fn mavie_rests_too_and_asks_for_nothing() {
    let mut mavie = at_the_first_step();
    let mood = |mavie: &Mavie, at| mavie.screen(at).mood(&mavie.now(at));
    assert_eq!(mood(&mavie, "2026-12-25 13:10"), Mood::Ready);

    mavie.owner("2026-12-25 13:10", NotWell);
    assert_eq!(mood(&mavie, "2026-12-25 13:10"), Mood::Asleep);

    mavie.owner("2026-12-25 13:11", CheckIn(Movement));
    assert_eq!(mood(&mavie, "2026-12-25 13:11"), Mood::Happy);
}

#[test]
fn the_question_does_not_come_either() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", NotWell);

    // The alarm set before may still come.
    let outcome = mavie.event("2026-12-25 10:30", AlarmFired);

    assert_eq!(outcome.pushes, []);
}

#[test]
fn a_start_counts_whatever_is_shown() {
    let mut office = Mavie::new();
    office.owner("2026-12-25 09:00", set_day("2026-12-25", Office));
    let mut skipped = Mavie::new();
    skipped.owner("2026-12-25 09:00", answer(Skip));
    let mut resting = at_the_first_step();
    resting.owner("2026-12-25 13:00", NotWell);

    let days = [
        at_the_first_step(),
        on_the_way(),
        office,
        skipped,
        resting,
        Mavie::new(),
    ];
    for mavie in days {
        assert_eq!(after(mavie, &[CheckIn(Movement)]), Started);
    }
}

#[test]
fn a_fresh_screen_tells_whether_it_was_saved() {
    let mut mavie = on_the_way();
    let at = "2026-12-25 13:10";
    let tapped = mavie.now(at);
    let lacks = |mavie: &Mavie, action| mavie.screen(at).lacks(&action, &tapped);
    assert!(lacks(&mavie, NotWell));

    mavie.owner(at, NotWell);
    assert!(!lacks(&mavie, NotWell));
    assert!(lacks(&mavie, TakeBackSkip));
    // These would have ended it.
    assert!(lacks(&mavie, SetOff));
    assert!(lacks(&mavie, pick(Lunch)));
    assert!(lacks(&mavie, answer(Skip)));

    mavie.owner(at, TakeBackSkip);
    assert!(lacks(&mavie, NotWell));
    assert!(!lacks(&mavie, TakeBackSkip));
}

#[test]
fn the_screen_of_an_older_backend_only_knows_that_the_day_was_skipped() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 13:10", answer(Skip));
    let mut older = serde_json::to_value(mavie.screen("2026-12-25 13:10")).unwrap();
    older.as_object_mut().unwrap().remove("not_well").unwrap();
    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.answer, Some(Answer::Skip));
    assert_eq!(older.situation(&mavie.now("2026-12-25 13:10")), Skipped);
}
