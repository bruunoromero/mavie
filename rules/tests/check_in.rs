mod common;

use common::{Mavie, SAO_PAULO, answer, is_about_another_habit, pick, set_day};
use mavie_rules::{
    Action::{self, CheckIn, InMeeting, Rest, SetOff, ShrinkTo, UndoCheckIn},
    Answer::Skip,
    DayKind::Home,
    Event,
    Habit::Movement,
    MovementSlot::{AfterWork, Lunch},
    Situation::{
        self, GetUp, HomeDay, Night, OfficeDay, OnTheWay, Planned, Question, Resting, Skipped,
        Started, Tiny,
    },
    TinyVersion::AtHome,
};

#[test]
fn a_check_in_is_still_there_later_that_day() {
    let mut mavie = Mavie::new();
    let before = mavie.screen("2026-12-24 11:00");
    assert_eq!(before.habit, Movement);
    assert!(!before.checked_in);

    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert!(mavie.screen("2026-12-24 21:00").checked_in);
}

#[test]
fn a_mistaken_check_in_can_be_undone_and_made_again() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    mavie.owner("2026-12-24 11:01", UndoCheckIn(Movement));
    assert!(!mavie.screen("2026-12-24 11:01").checked_in);

    mavie.owner("2026-12-24 19:00", CheckIn(Movement));
    assert!(mavie.screen("2026-12-24 19:00").checked_in);
}

#[test]
fn a_double_tap_is_one_check_in() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    mavie.owner("2026-12-24 11:01", UndoCheckIn(Movement));

    assert!(!mavie.screen("2026-12-24 11:01").checked_in);
}

#[test]
fn undoing_today_leaves_earlier_days_alone() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    mavie.owner("2026-12-25 11:00", UndoCheckIn(Movement));

    assert!(!mavie.screen("2026-12-25 11:00").checked_in);
    assert!(mavie.screen("2026-12-24 21:00").checked_in);
}

#[test]
fn a_check_in_after_midnight_counts_for_the_day_still_being_lived() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 00:30", CheckIn(Movement));

    assert!(mavie.screen("2026-12-24 23:00").checked_in);
    assert!(mavie.screen("2026-12-25 03:59").checked_in);
    assert!(!mavie.screen("2026-12-25 04:00").checked_in);
}

#[test]
fn today_follows_the_phone_when_the_owner_travels() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 21:00", CheckIn(Movement));

    // The same moment is already the morning of the 25th in Tokyo.
    mavie.travel_to("Asia/Tokyo");
    assert!(!mavie.screen("2026-12-25 09:00").checked_in);
    mavie.owner("2026-12-25 09:00", CheckIn(Movement));

    mavie.travel_to(SAO_PAULO);
    assert!(mavie.screen("2026-12-24 21:30").checked_in);
    assert!(mavie.screen("2026-12-25 11:00").checked_in);
}

#[test]
fn checking_in_sends_nothing_and_schedules_nothing() {
    let mut mavie = Mavie::new();
    let before = mavie.event("2026-12-24 10:59", Event::AlarmFired);

    let outcome = mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    assert_eq!(outcome.pushes, []);
    assert_eq!(outcome.next_wake, before.next_wake);
}

#[test]
fn a_stray_alarm_changes_nothing() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 11:00", CheckIn(Movement));

    let outcome = mavie.event("2026-12-24 12:00", Event::AlarmFired);

    assert_eq!(outcome.pushes, []);
    assert!(mavie.screen("2026-12-24 12:00").checked_in);
}

/// What the owner did that day, and when.
type Before<'a> = &'a [(&'a str, Action)];

/// The owner does all of `before` on `day`, and starts at `started`. Returns what was shown until
/// then, and when a push comes on that day if the start stands, and if it is undone at `undone`.
fn start_from(
    day: &str,
    before: Before,
    started: &str,
    undone: &str,
) -> (Situation, Vec<String>, Vec<String>) {
    let on = |time: &str| format!("{day} {time}");
    let mut mavie = Mavie::new();
    let mut wake = mavie.event(&on("04:00"), Event::AlarmFired).next_wake;
    for (time, action) in before {
        mavie.alarms_until(&on(time), wake);
        wake = mavie.owner(&on(time), action.clone()).next_wake;
    }
    mavie.alarms_until(&on(started), wake);
    let shown = mavie.situation(&on(started));
    let after_start = mavie.owner(&on(started), CheckIn(Movement)).next_wake;
    assert_eq!(mavie.situation(&on(started)), Started);

    let times = |mavie: &mut Mavie, wake| {
        let sent = mavie.alarms_until(&on("23:59"), wake).into_iter();
        let about_movement = sent.filter(|(_, push)| !is_about_another_habit(push));
        about_movement
            .map(|(at, _)| at.replace(&on(""), ""))
            .collect()
    };
    let if_it_stands = times(&mut mavie.clone(), after_start);
    let after_undo = mavie.owner(&on(undone), UndoCheckIn(Movement));
    assert!(after_undo.pushes.is_empty(), "nothing is sent at once");
    let if_undone = times(&mut mavie, after_undo.next_wake);
    (shown, if_it_stands, if_undone)
}

#[test]
fn a_check_in_ends_the_pushes_of_the_day_whatever_was_shown() {
    let friday = "2026-12-25";
    let thursday = "2026-12-24";
    let lunch = ("09:00", pick(Lunch));
    let set_off = ("12:50", SetOff);
    let meeting = ("12:50", InMeeting);
    let evening = ["18:45", "18:55", "19:05", "19:15"];
    // Undone, it leaves only what is still to come.
    #[rustfmt::skip]
    let days: [(_, Before, _, _, _, &[&str]); 14] = [
        (friday, &[], Question, "09:00", "10:29", &["10:30", "18:45", "18:55", "19:05", "19:15"]),
        (friday, &[], Question, "09:00", "10:31", &evening),
        (friday, &[], Question, "15:00", "18:50", &evening[1..]),
        (friday, &[], GetUp(AfterWork), "18:50", "19:00", &evening[2..]),
        (friday, &[], Night, "21:00", "21:01", &[]),
        (friday, std::slice::from_ref(&lunch), Planned(Lunch), "10:00", "13:00", &["13:05", "13:15"]),
        (friday, std::slice::from_ref(&lunch), GetUp(Lunch), "12:50", "13:10", &["13:15"]),
        (friday, &[lunch.clone(), set_off], OnTheWay, "12:55", "13:05", &["13:10", "13:20"]),
        (friday, &[lunch.clone(), ("12:50", ShrinkTo(AtHome))], Tiny(AtHome), "12:55", "13:05", &["13:10", "13:20"]),
        (friday, &[lunch.clone(), meeting], Situation::InMeeting, "13:00", "13:25", &["13:30", "13:40"]),
        (friday, &[("09:00", answer(Skip))], Skipped, "15:00", "15:01", &[]),
        (friday, &[lunch.clone(), ("12:50", Rest)], Resting, "13:00", "13:10", &["13:15"]),
        (thursday, &[], OfficeDay, "12:00", "12:01", &[]),
        (thursday, &[("19:10", set_day(thursday, Home))], HomeDay, "19:20", "19:21", &[]),
    ];
    for (day, before, shown, started, undone, still_ahead) in days {
        let (was_shown, if_it_stands, if_undone) = start_from(day, before, started, undone);

        assert_eq!(was_shown, shown, "at {started}");
        assert!(if_it_stands.is_empty(), "{shown:?}: {if_it_stands:?}");
        assert_eq!(if_undone, still_ahead, "{shown:?} undone at {undone}");
    }
}
