//! When the owner moves: each weekday has its own time or none, and any of the next days can
//! differ.

use crate::common;

use common::{
    Mavie, SAO_PAULO, clock, day, free, is_about_another_habit, move_to, new_owner, set_day,
    weekday, with_notes,
};
use mavie_rules::{
    Action::{self, CheckIn, ConfirmWeek, EndWelcome, Later, Set, Skip, TakeBackSkip},
    Clash::{self, CallsTooLate, Past, SilentAgain, StillSilent},
    DayChange::{self, At, Free, Normal},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    InBloom,
    Message::{self, NudgeAfter, NudgeBefore, NudgeFirst, NudgeLast},
    Setting::{self, FirstNudge, MealsAt, SilentFrom, SilentUntil},
    Situation::{AskWeek, Comeback, FreeDay, GetUp, Night, Planned, Skipped},
    Weekday::{self, Friday, Monday, Saturday, Sunday, Thursday, Tuesday, Wednesday},
};

// The 24th of December is a Thursday, and a free day. Fridays, Saturdays, Sundays and Tuesdays are
// Movement Days at 19:00.

/// The time of each day from tomorrow on, or `-`, with a `*` if it isn't what its weekday is.
fn coming(mavie: &Mavie, at: &str) -> String {
    let screen = mavie.screen(at);
    let days = screen.coming_days().iter().map(|it| {
        let time = it.time.map(|at| at.strftime("%H:%M").to_string());
        let mark = if it.is_different() { "*" } else { "" };
        format!("{}{mark}", time.unwrap_or("-".to_owned()))
    });
    days.collect::<Vec<_>>().join(" ")
}

fn nudges_on(mavie: &mut Mavie, day: &str, at: &str) -> Vec<String> {
    let opened = mavie.event(&format!("{day} {at}"), AppOpened);
    let nudges = mavie.nudges_of(day, opened).into_iter();
    nudges.map(|(at, _)| at).collect()
}

/// The owner does this on Friday the 25th. Tells when Nudges follow that day.
fn after(mavie: &mut Mavie, at: &str, action: Action) -> Vec<(String, Message)> {
    let outcome = mavie.owner(&format!("2026-12-25 {at}"), action);
    mavie.nudges_of("2026-12-25", outcome)
}

fn times(nudges: Vec<(String, Message)>) -> Vec<String> {
    nudges.into_iter().map(|(at, _)| at).collect()
}

#[test]
fn each_weekday_has_a_time_of_its_own() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    mavie.owner(at, Set(weekday(Saturday, Some("11:30"))));
    mavie.owner(at, Set(weekday(Monday, Some("20:00"))));
    mavie.owner(at, Set(weekday(Sunday, None)));

    assert_eq!(coming(&mavie, at), "19:00 11:30 - 20:00 19:00 - -");
    assert_eq!(mavie.situation("2026-12-26 09:00"), Planned(clock("11:30")));
    assert_eq!(mavie.situation("2026-12-27 09:00"), FreeDay);
    assert_eq!(
        nudges_on(&mut mavie.clone(), "2026-12-26", "09:00"),
        ["11:15", "11:25", "11:35", "11:45"]
    );
    assert_eq!(
        nudges_on(&mut mavie, "2026-12-28", "09:00"),
        ["19:45", "19:55", "20:05", "20:15"]
    );
}

#[test]
fn nothing_is_asked_in_the_morning() {
    let mut mavie = Mavie::new();
    let opened = mavie.event("2026-12-24 20:00", AppOpened);
    let sent = mavie.alarms_until("2026-12-25 18:44", opened.next_wake);
    assert!(sent.iter().all(|(_, push)| is_about_another_habit(push)));
}

#[test]
fn one_date_differs_and_the_week_after_is_normal_again() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    mavie.owner(at, move_to("2026-12-25", "12:00"));
    mavie.owner(at, free("2026-12-26"));
    mavie.owner(at, move_to("2026-12-28", "20:00"));
    // What is as the week says is no exception.
    mavie.owner(at, move_to("2026-12-27", "19:00"));
    mavie.owner(at, free("2026-12-30"));

    assert_eq!(coming(&mavie, at), "12:00* -* 19:00 20:00* 19:00 - -");
    assert_eq!(
        mavie.screen("2027-01-01 09:00").time(),
        Some(clock("19:00"))
    );
    assert_eq!(mavie.screen("2027-01-04 09:00").time(), None);

    for day in ["2026-12-25", "2026-12-26", "2026-12-28"] {
        mavie.owner(at, set_day(day, Normal));
    }
    assert_eq!(coming(&mavie, at), "19:00 19:00 19:00 - 19:00 - -");
}

#[test]
fn a_date_stays_as_said_when_the_week_changes_also_through_the_same() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    mavie.owner(at, move_to("2026-12-25", "12:00"));
    mavie.owner(at, free("2026-12-26"));

    mavie.owner(at, Set(weekday(Friday, Some("20:00"))));
    mavie.owner(at, Set(weekday(Saturday, Some("20:00"))));
    assert_eq!(coming(&mavie, at), "12:00* -* 19:00 - 19:00 - -");

    mavie.owner(at, Set(weekday(Friday, Some("12:00"))));
    mavie.owner(at, Set(weekday(Saturday, None)));
    assert_eq!(coming(&mavie, at), "12:00 - 19:00 - 19:00 - -");
    mavie.owner(at, Set(weekday(Friday, Some("13:00"))));
    mavie.owner(at, Set(weekday(Saturday, Some("13:00"))));
    assert_eq!(coming(&mavie, at), "12:00* -* 19:00 - 19:00 - -");
    // Only what the owner says about the date itself lets it follow the week again.
    mavie.owner(at, set_day("2026-12-25", Normal));
    mavie.owner(at, move_to("2026-12-26", "13:00"));
    mavie.owner(at, Set(weekday(Friday, Some("14:00"))));
    mavie.owner(at, Set(weekday(Saturday, Some("14:00"))));
    assert_eq!(coming(&mavie, at), "14:00 14:00 19:00 - 19:00 - -");

    mavie.owner(at, free("2026-12-29"));
    mavie.owner(at, Set(weekday(Tuesday, None)));
    mavie.owner(at, Set(weekday(Tuesday, Some("19:00"))));
    assert_eq!(coming(&mavie, at), "14:00 14:00 19:00 - -* - -");
}

#[test]
fn only_today_and_the_next_seven_days_can_be_changed() {
    let mut mavie = Mavie::new();
    let at = "2026-12-25 04:00";
    for day in ["2026-12-24", "2027-01-01", "2027-01-02"] {
        mavie.owner(at, move_to(day, "12:00"));
    }
    assert_eq!(mavie.screen("2026-12-24 11:00").time(), None);
    assert_eq!(
        mavie.screen("2027-01-01 11:00").time(),
        Some(clock("12:00"))
    );
    assert_eq!(
        mavie.screen("2027-01-02 11:00").time(),
        Some(clock("19:00"))
    );
}

#[test]
fn a_day_lasts_from_four_to_four_and_is_the_one_where_the_owner_is() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 21:00", free("2026-12-25"));
    assert_eq!(mavie.screen("2026-12-25 03:59").time(), None);
    assert_eq!(mavie.situation("2026-12-25 09:00"), FreeDay);

    // The same moment is already Friday morning in Tokyo.
    mavie.travel_to("Asia/Tokyo");
    assert_eq!(mavie.situation("2026-12-25 09:00"), FreeDay);
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "12:00"));
    mavie.travel_to(SAO_PAULO);
    assert_eq!(mavie.screen("2026-12-24 21:30").time(), None);
    assert_eq!(mavie.situation("2026-12-25 09:00"), Planned(clock("12:00")));
}

#[test]
fn the_time_follows_the_phone_and_no_nudge_comes_twice() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
    assert_eq!(mavie.event("2026-12-25 12:45", AlarmFired).pushes.len(), 1);
    // An hour further west.
    mavie.travel_to("America/Manaus");
    assert_eq!(mavie.situation("2026-12-25 11:50"), Planned(clock("13:00")));
    assert_eq!(
        nudges_on(&mut mavie, "2026-12-25", "11:50"),
        ["12:55", "13:05", "13:15"]
    );
}

#[test]
fn a_time_after_midnight_belongs_to_the_evening_before() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    mavie.owner(at, Set(SilentFrom(clock("02:00"))));
    mavie.owner(at, Set(weekday(Friday, Some("00:30"))));

    assert_eq!(mavie.situation("2026-12-25 00:20"), Night);
    assert_eq!(mavie.situation("2026-12-25 23:00"), Planned(clock("00:30")));
    assert_eq!(mavie.situation("2026-12-26 00:15"), GetUp);
    let opened = mavie.event("2026-12-25 23:00", AppOpened);
    let sent = mavie.alarms_until("2026-12-26 03:59", opened.next_wake);
    assert_eq!(
        sent.iter().map(|(at, _)| at.as_str()).collect::<Vec<_>>(),
        [
            "2026-12-26 00:15",
            "2026-12-26 00:25",
            "2026-12-26 00:35",
            "2026-12-26 00:45"
        ]
    );
}

#[test]
fn another_time_today_calls_around_that_one_only() {
    // Before the first Nudge, among them, and after the last one.
    for at in ["10:00", "12:50", "13:40"] {
        let mut mavie = Mavie::new();
        let moved = mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "13:00"));
        mavie.alarms_until(&format!("2026-12-25 {at}"), moved.next_wake);

        let nudges = after(&mut mavie, at, move_to("2026-12-25", "20:00"));

        let all = [NudgeFirst, NudgeBefore, NudgeAfter, NudgeLast];
        let expected = ["19:45", "19:55", "20:05", "20:15"].map(str::to_owned);
        let expected: Vec<_> = expected.into_iter().zip(all).collect();
        assert_eq!(nudges, expected, "at {at}");
    }
}

#[test]
fn a_time_a_few_minutes_away_has_only_the_nudges_still_ahead() {
    let soon = after(&mut Mavie::new(), "12:50", move_to("2026-12-25", "13:00"));
    assert_eq!(times(soon), ["12:55", "13:05", "13:15"]);
    assert_eq!(
        times(after(
            &mut Mavie::new(),
            "12:56",
            move_to("2026-12-25", "13:00")
        )),
        ["13:05", "13:15"]
    );
    // Tapped a moment before it came, and saved a moment after.
    let mut mavie = Mavie::new();
    let late = after(&mut mavie, "13:00:01", move_to("2026-12-25", "13:00"));
    assert_eq!(times(late), ["13:05", "13:15"]);
    assert_eq!(mavie.situation("2026-12-25 13:01"), GetUp);
}

#[test]
fn a_nudge_whose_alarm_is_late_does_not_come_for_another_time() {
    for to in ["12:20", "12:50", "15:00"] {
        for action in [move_to("2026-12-25", to), Set(weekday(Friday, Some(to)))] {
            let mut mavie = Mavie::new();
            mavie.owner("2026-12-25 09:00", Set(weekday(Friday, Some("13:00"))));
            let moved = mavie.owner("2026-12-25 12:46", action);
            assert!(moved.pushes.is_empty());
            let late = mavie.event("2026-12-25 12:46:30", AlarmFired);
            let was_over =
                to == "12:20" && mavie.screen("2026-12-25 12:47").time() != Some(clock(to));
            // A weekday whose new time is over leaves today as it was.
            assert_eq!(late.pushes.len(), usize::from(was_over), "{to}");
        }
    }
}

#[test]
fn another_time_ends_a_later_and_the_same_one_does_not() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 18:46", Later);
    let later = after(&mut mavie, "18:47", move_to("2026-12-25", "19:00"));
    assert_eq!(times(later), ["19:16", "19:26", "19:36"]);

    let moved = after(&mut mavie, "18:48", move_to("2026-12-25", "21:00"));
    assert_eq!(times(moved), ["20:45", "20:55", "21:05", "21:15"]);
    assert_eq!(mavie.situation("2026-12-25 18:48"), Planned(clock("21:00")));
}

#[test]
fn not_today_stays_free_of_nudges_and_can_be_taken_back_by_a_time() {
    let mut mavie = Mavie::new();
    assert_eq!(after(&mut mavie, "09:00", Skip), []);
    assert_eq!(mavie.situation("2026-12-25 09:00"), Skipped);
    let at = "2026-12-25 09:01";
    let same_time = move_to("2026-12-25", "19:00");
    assert!(mavie.screen(at).lacks(&same_time, &mavie.now(at)));

    for back in [same_time, move_to("2026-12-25", "20:00"), TakeBackSkip] {
        let mut mavie = mavie.clone();
        assert_eq!(
            after(&mut mavie, "09:01", back.clone()).len(),
            4,
            "{back:?}"
        );
        assert!(!mavie.screen(at).lacks(&back, &mavie.now(at)));
        assert!(!mavie.screen(at).skipped);
    }
}

#[test]
fn a_free_day_can_have_a_time_for_once() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 15:00";
    assert_eq!(mavie.situation(at), FreeDay);
    let moved = mavie.owner(at, move_to("2026-12-24", "18:00"));
    assert_eq!(mavie.situation(at), Planned(clock("18:00")));
    assert_eq!(mavie.nudges_of("2026-12-24", moved).len(), 4);
    // It makes the target no higher.
    assert_eq!(mavie.screen(at).flowers().len(), 4);

    mavie.owner("2026-12-24 15:01", CheckIn(Movement));
    assert!(mavie.screen("2026-12-24 15:01").flowers()[0]);
}

#[test]
fn a_time_for_today_must_be_ahead_and_outside_silence_and_nothing_else() {
    let mut mavie = Mavie::new();
    let conflict = |mavie: &Mavie, now: &str, at: &str| {
        let now = mavie.now(&format!("2026-12-25 {now}"));
        let found = mavie
            .screen_at(&now)
            .day_conflict(day("2026-12-25"), clock(at), &now);
        found.map(|it| (it.clash, it.instead))
    };
    assert_eq!(conflict(&mavie, "15:00", "15:01"), None);
    // Its last Nudge would come in silence.
    assert_eq!(conflict(&mavie, "15:00", "23:50"), None);
    let past = |instead| Some((Past, Some(clock(instead))));
    assert_eq!(conflict(&mavie, "15:00", "15:00"), past("15:05"));
    assert_eq!(conflict(&mavie, "15:02", "13:00"), past("15:05"));
    let silent = Some((SilentAgain, Some(clock("23:55"))));
    assert_eq!(conflict(&mavie, "15:00", "00:30"), silent);
    let still = Some((StillSilent, Some(clock("10:30"))));
    assert_eq!(conflict(&mavie, "09:00", "07:00"), still);
    // None is left.
    assert_eq!(conflict(&mavie, "23:59", "23:30"), Some((Past, None)));

    mavie.owner("2026-12-25 15:00", move_to("2026-12-25", "00:30"));
    assert_eq!(
        mavie.screen("2026-12-25 15:00").time(),
        Some(clock("19:00"))
    );
    // It may cost a Nudge.
    let late = after(&mut mavie, "15:00", move_to("2026-12-25", "23:50"));
    assert_eq!(times(late), ["23:35", "23:45", "23:55"]);
}

#[test]
fn a_time_to_begin_with_is_one_that_can_be() {
    let suggested = |mavie: &Mavie, now: &str, of: &str| {
        let now = mavie.now(now);
        mavie.screen_at(&now).suggested_time(day(of), &now)
    };
    let mut mavie = Mavie::new();
    let (thursday, friday) = ("2026-12-24", "2026-12-25");
    // What most days have.
    assert_eq!(
        suggested(&mavie, "2026-12-24 09:00", thursday),
        Some(clock("19:00"))
    );
    assert_eq!(
        suggested(&mavie, "2026-12-24 19:02", thursday),
        Some(clock("19:05"))
    );
    assert_eq!(suggested(&mavie, "2026-12-24 23:59", thursday), None);
    mavie.owner("2026-12-24 09:00", move_to(friday, "12:00"));
    assert_eq!(
        suggested(&mavie, "2026-12-24 09:00", friday),
        Some(clock("12:00"))
    );
    mavie.owner("2026-12-24 09:00", free(friday));
    assert_eq!(
        suggested(&mavie, "2026-12-24 09:00", friday),
        Some(clock("19:00"))
    );
}

#[test]
fn a_switch_frees_a_date_or_gives_it_the_time_it_should_have() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    let switch = |mavie: &mut Mavie, which: usize| -> DayChange {
        let (screen, now) = (mavie.screen(at), mavie.now(at));
        let planned = screen.coming_days()[which];
        let to = screen.switch_day(&planned, &now);
        mavie.owner(
            at,
            Action::SetDay {
                day: planned.day,
                to,
            },
        );
        to
    };
    assert_eq!(switch(&mut mavie, 0), Free);
    assert_eq!(switch(&mut mavie, 0), Normal);
    // A Monday is free.
    assert_eq!(switch(&mut mavie, 3), At(clock("19:00")));
    assert_eq!(switch(&mut mavie, 3), Free);
    assert_eq!(coming(&mavie, at), "19:00 19:00 19:00 - 19:00 - -");
}

#[test]
fn a_weekday_switched_on_again_has_its_time_back() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    let switch = |mavie: &mut Mavie, which| {
        let settings = mavie.screen(at).settings;
        let setting = settings.switch_weekday(which, settings.week.time(which).is_none());
        mavie.owner(at, Set(setting));
        setting
    };
    mavie.owner(at, Set(weekday(Saturday, Some("11:30"))));
    assert_eq!(switch(&mut mavie, Saturday), weekday(Saturday, None));
    assert_eq!(
        switch(&mut mavie, Saturday),
        weekday(Saturday, Some("11:30"))
    );
    // One that never had any begins with that of most others.
    assert_eq!(switch(&mut mavie, Monday), weekday(Monday, Some("19:00")));
    // Also by a second tap before the first is saved.
    let settings = mavie.screen(at).settings;
    assert_eq!(
        settings.switch_weekday(Saturday, true),
        weekday(Saturday, Some("11:30"))
    );
}

#[test]
fn the_last_weekday_cannot_go() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    for it in [Tuesday, Friday, Saturday] {
        mavie.owner(at, Set(weekday(it, None)));
    }
    let last = weekday(Sunday, None);
    let conflict = mavie.screen(at).conflict(last, &mavie.now(at)).unwrap();
    assert_eq!((conflict.clash, conflict.instead), (Clash::LastDay, None));
    mavie.owner(at, Set(last));
    let settings = mavie.screen(at).settings;
    assert_eq!(settings.week.time(Sunday), Some(clock("19:00")));
    assert_eq!(settings.movement_target(), 1);

    // A date may still be the last one that is freed.
    mavie.owner(at, free("2026-12-27"));
    assert_eq!(coming(&mavie, at), "- - -* - - - -");
}

#[test]
fn a_single_date_binds_the_silent_hours_and_the_first_nudge() {
    let mut mavie = Mavie::new();
    let at = "2026-12-24 09:00";
    let found = |mavie: &Mavie, now: &str, wanted: Setting| {
        let found = mavie.screen(now).conflict(wanted, &mavie.now(now));
        found.map(|it| (it.clash, it.instead))
    };
    let (early, late) = (SilentUntil(clock("11:30")), SilentFrom(clock("22:30")));
    assert_eq!(found(&mavie, at, early), None);
    assert_eq!(found(&mavie, at, late), None);

    mavie.owner(at, move_to("2026-12-26", "11:00"));
    mavie.owner(at, move_to("2026-12-27", "23:00"));
    let half_past_ten = Some((Clash::Silences, None));
    assert_eq!(found(&mavie, at, early), half_past_ten);
    let after_it = Some(SilentFrom(clock("23:20")));
    assert_eq!(found(&mavie, at, late), Some((Clash::Silences, after_it)));
    let too_soon = found(&mavie, at, FirstNudge(20));
    assert_eq!(too_soon, Some((Clash::CallsTooSoon, None)));
    mavie.owner(at, Set(early));
    assert_eq!(mavie.screen(at).settings.silence.until, clock("10:30"));
    // Not once they are over.
    assert_eq!(found(&mavie, "2026-12-28 09:00", early), None);
    assert_eq!(found(&mavie, "2026-12-28 09:00", late), None);

    // A date must go with all of that itself.
    let (screen, now) = (mavie.screen(at), mavie.now(at));
    let conflict = screen.day_conflict(day("2026-12-25"), clock("23:50"), &now);
    let conflict = conflict.unwrap();
    assert_eq!(conflict.clash, CallsTooLate);
    assert_eq!(conflict.instead, Some(clock("23:40")));
    mavie.owner(at, move_to("2026-12-25", "23:50"));
    assert_eq!(
        mavie.screen("2026-12-25 09:00").time(),
        Some(clock("19:00"))
    );
}

#[test]
fn todays_time_binds_silence_only_by_itself_and_only_while_it_is_ahead() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 15:00", move_to("2026-12-25", "23:50"));
    let found = |now: &str, wanted: Setting| {
        let found = mavie.screen(now).conflict(wanted, &mavie.now(now));
        found.map(|it| it.clash)
    };
    // What has nothing to do with it can be set, although its last Nudge comes in silence.
    assert_eq!(found("2026-12-25 15:00", MealsAt(clock("22:05"))), None);
    let half_past_eleven = SilentFrom(clock("23:30"));
    assert_eq!(
        found("2026-12-25 15:00", half_past_eleven),
        Some(Clash::Silences)
    );
    assert_eq!(found("2026-12-25 23:50", half_past_eleven), None);
}

#[test]
fn events_that_repeat_change_nothing() {
    for action in [
        move_to("2026-12-25", "20:00"),
        move_to("2026-12-26", "20:00"),
        free("2026-12-26"),
        set_day("2026-12-26", Normal),
        Set(weekday(Friday, Some("20:00"))),
        Set(weekday(Friday, None)),
        Skip,
        TakeBackSkip,
        ConfirmWeek,
    ] {
        let mut mavie = Mavie::new();
        let once = mavie.owner("2026-12-25 15:00", action.clone());
        let shown = mavie.screen("2026-12-25 15:00");
        let twice = mavie.owner("2026-12-25 15:00", action.clone());
        assert_eq!(mavie.screen("2026-12-25 15:00"), shown, "{action:?}");
        assert_eq!(once.next_wake, twice.next_wake, "{action:?}");
        assert!(!shown.lacks(&action, &mavie.now("2026-12-25 15:00")));
    }
}

#[test]
fn a_fresh_screen_tells_whether_a_date_was_saved() {
    let mut mavie = Mavie::new();
    let tapped = mavie.now("2026-12-24 11:00");
    let tuesday = free("2026-12-29");
    assert!(mavie.screen("2026-12-24 11:01").lacks(&tuesday, &tapped));
    mavie.owner("2026-12-24 11:00", tuesday.clone());

    // It is about Tuesday, so that a new day has begun doesn't matter.
    for at in ["2026-12-24 11:01", "2026-12-25 04:00"] {
        assert!(!mavie.screen(at).lacks(&tuesday, &tapped));
        for other in [
            move_to("2026-12-29", "19:00"),
            set_day("2026-12-29", Normal),
        ] {
            assert!(mavie.screen(at).lacks(&other, &tapped));
        }
    }
    // One that can no longer be changed proves nothing.
    let over = mavie.screen("2026-12-30 04:00");
    assert!(!over.lacks(&move_to("2026-12-29", "19:00"), &tapped));
}

#[test]
fn a_freed_date_does_not_count_for_a_lapse_and_a_skip_does() {
    // The third Movement Day before Tuesday is Friday.
    let on_tuesday = |on_friday: &[(&str, Action)]| {
        let mut mavie = Mavie::new();
        mavie.event("2026-12-24 20:00", AlarmFired);
        for (at, action) in on_friday {
            mavie.owner(at, action.clone());
        }
        mavie.situation("2026-12-29 09:00")
    };
    let at = "2026-12-24 20:00";
    assert_eq!(on_tuesday(&[]), Comeback);
    assert_eq!(on_tuesday(&[("2026-12-25 09:00", Skip)]), Comeback);
    let normal = Planned(clock("19:00"));
    assert_eq!(on_tuesday(&[(at, free("2026-12-25"))]), normal);
    // A day with a time for once does.
    assert_eq!(
        on_tuesday(&[
            (at, free("2026-12-25")),
            (at, move_to("2026-12-28", "12:00"))
        ]),
        Comeback
    );
}

#[test]
fn with_one_day_a_week_a_lapse_takes_three_weeks() {
    let mut mavie = Mavie::new();
    for it in [Tuesday, Friday, Saturday] {
        mavie.owner("2026-11-30 09:00", Set(weekday(it, None)));
    }
    for day in ["2026-12-08", "2026-12-15", "2026-12-22"] {
        mavie.event(&format!("{day} 09:00"), AppOpened);
    }
    assert_eq!(mavie.situation("2026-12-20 09:00"), Planned(clock("19:00")));
    assert_eq!(mavie.situation("2026-12-26 09:00"), FreeDay);
    assert_eq!(mavie.situation("2026-12-27 09:00"), Comeback);
}

#[test]
fn a_change_of_the_week_leaves_the_past_as_it_was() {
    // If Wednesday and Thursday had been Movement Days too, Friday would be in a Lapse.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", Skip);
    for it in [Wednesday, Thursday] {
        mavie.owner("2026-12-25 04:30", Set(weekday(it, Some("19:00"))));
    }
    assert_eq!(mavie.situation("2026-12-25 09:00"), Planned(clock("19:00")));

    // Three went by, and stay what they were.
    let mut mavie = with_notes(&[]);
    mavie.owner("2026-12-25 09:00", move_to("2026-12-28", "19:00"));
    for it in [Friday, Saturday, Sunday] {
        mavie.owner("2026-12-28 05:00", Set(weekday(it, None)));
    }
    assert_eq!(mavie.situation("2026-12-28 09:00"), Comeback);
}

#[test]
fn a_week_changed_twice_across_a_date_line_keeps_the_oldest_past() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Pacific/Auckland");
    // Still the 23rd in São Paulo.
    mavie.owner("2026-12-24 09:00", Set(weekday(Monday, Some("12:00"))));
    mavie.travel_to(SAO_PAULO);
    mavie.owner("2026-12-23 18:00", Set(weekday(Wednesday, Some("19:00"))));

    let at = "2026-12-23 18:00";
    assert_eq!(mavie.screen(at).time(), Some(clock("19:00")));
    assert_eq!(coming(&mavie, at), "- 19:00 19:00 19:00 12:00 19:00 19:00");
}

#[test]
fn a_weekday_whose_new_time_is_over_begins_next_week() {
    // Today stays as it was: free, or at its time.
    let mut mavie = Mavie::new();
    let at = "2026-12-24 20:00";
    mavie.owner(at, Set(weekday(Thursday, Some("18:00"))));
    assert_eq!(mavie.screen(at).time(), None);
    assert!(coming(&mavie, at).ends_with(" 18:00"));
    mavie.owner(at, Set(weekday(Thursday, Some("21:00"))));
    assert_eq!(mavie.screen(at).time(), Some(clock("21:00")));

    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 15:00", Set(weekday(Friday, Some("20:00"))));
    let nudges = after(&mut mavie, "15:01", Set(weekday(Friday, Some("12:00"))));
    assert_eq!(times(nudges), ["19:45", "19:55", "20:05", "20:15"]);
    assert_eq!(
        mavie.screen("2027-01-01 09:00").time(),
        Some(clock("12:00"))
    );
    // The days before are still what they were before both.
    assert_eq!(
        mavie.screen("2026-12-18 09:00").time(),
        Some(clock("19:00"))
    );
}

#[test]
fn a_weekday_switched_off_and_on_again_after_its_time_gives_today_back() {
    let on = |mavie: &Mavie, at: &str| Set(mavie.screen(at).settings.switch_weekday(Friday, true));
    let mut mavie = Mavie::new();
    mavie.event("2026-12-25 09:00", AppOpened);
    assert_eq!(after(&mut mavie, "19:02", Set(weekday(Friday, None))), []);
    let again = on(&mavie, "2026-12-25 19:03");
    let nudges = after(&mut mavie, "19:03", again);
    assert_eq!(times(nudges), ["19:05", "19:15"]);
    // It counts for a Lapse, with Saturday and Sunday.
    assert_eq!(mavie.situation("2026-12-29 09:00"), Comeback);

    // What it gets back is the time that it had, and not one that was over from the start.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 20:02", Set(weekday(Friday, Some("12:00"))));
    mavie.owner("2026-12-25 20:03", Set(weekday(Friday, None)));
    let again = on(&mavie, "2026-12-25 20:04");
    mavie.owner("2026-12-25 20:04", again);
    let at = "2026-12-25 20:05";
    assert_eq!(mavie.screen(at).time(), Some(clock("19:00")));
    assert!(coming(&mavie, at).ends_with(" 12:00"));

    // One that was off when today began has nothing to give back.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 19:02", Set(weekday(Friday, None)));
    let again = on(&mavie, "2027-01-01 19:03");
    mavie.owner("2027-01-01 19:03", again);
    assert_eq!(mavie.screen("2027-01-01 19:04").time(), None);
}

#[test]
fn a_weekday_put_back_to_a_time_that_is_over_gives_today_back() {
    // Whatever it was meanwhile, and how often.
    for detour in [
        &["21:00"][..],
        &["21:00", "20:30"],
        &["12:00"],
        &["21:00", "12:00"],
    ] {
        let mut mavie = Mavie::new();
        for at in detour {
            mavie.owner("2026-12-25 19:06", Set(weekday(Friday, Some(at))));
        }
        let nudges = after(&mut mavie, "19:07", Set(weekday(Friday, Some("19:00"))));
        assert_eq!(times(nudges), ["19:15"], "{detour:?}");
        let time = mavie.screen("2026-12-25 19:08").time();
        assert_eq!(time, Some(clock("19:00")), "{detour:?}");
    }

    // Also one that it got today, before it is switched off or mistyped.
    for detour in [None, Some("21:00")] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 15:00", Set(weekday(Friday, Some("17:30"))));
        mavie.owner("2026-12-25 17:40", Set(weekday(Friday, detour)));
        let nudges = after(&mut mavie, "17:41", Set(weekday(Friday, Some("17:30"))));
        assert_eq!(times(nudges), ["17:45"], "{detour:?}");
    }
}

#[test]
fn a_new_owner_who_ends_the_welcome_late_has_a_free_day() {
    // A Friday, for which Mavie suggests 18:00.
    let ended = |at: &str| {
        let mut mavie = new_owner();
        mavie.owner(at, EndWelcome);
        mavie.situation(at)
    };
    assert_eq!(ended("2026-12-25 12:00"), Planned(clock("18:00")));
    assert_eq!(ended("2026-12-25 18:00"), FreeDay);
}

#[test]
fn an_owner_from_before_is_asked_once_and_hears_nothing_about_moving_until_then() {
    let mut mavie = Mavie::stored("{}");
    let opened = mavie.event("2026-12-07 09:00", AppOpened);
    assert_eq!(mavie.situation("2026-12-07 09:00"), AskWeek);
    let screen = mavie.screen("2026-12-07 09:00");
    assert!(screen.asks_for_week);
    assert_eq!(screen.flowers(), [false; 3]);
    let week = Weekday::ALL.map(|it| screen.settings.week.time(it));
    let six = Some(clock("18:00"));
    assert_eq!(week, [six, None, six, None, six, None, None]);

    let mut sent = mavie.alarms_until("2026-12-14 08:00", opened.next_wake);
    // Something else matters more.
    assert_eq!(mavie.situation("2026-12-14 22:00"), Night);
    // What they change on the way isn't the answer yet.
    mavie.owner("2026-12-14 08:00", Set(weekday(Sunday, Some("20:00"))));
    let screen = mavie.screen("2026-12-14 08:00");
    assert_eq!(screen.settings.movement_target(), 4);
    assert_eq!(screen.flowers(), [false; 3]);
    assert_eq!(screen.in_bloom(), Some(InBloom::Room(3)));
    assert_eq!(screen.coming_days(), []);
    let set = mavie.owner("2026-12-14 08:00", Set(weekday(Sunday, None)));
    sent.extend(mavie.alarms_until("2026-12-21 08:00", set.next_wake));
    assert!(sent.iter().all(|(_, push)| is_about_another_habit(push)));
    assert_eq!(mavie.situation("2026-12-21 08:00"), AskWeek);

    let now = mavie.now("2026-12-21 08:00");
    assert!(mavie.screen_at(&now).lacks(&ConfirmWeek, &now));
    mavie.owner("2026-12-21 08:00", ConfirmWeek);
    assert!(!mavie.screen_at(&now).lacks(&ConfirmWeek, &now));
    // No day before the answer counts for a Lapse: Monday, Wednesday and Friday are the first.
    for day in ["2026-12-21", "2026-12-23", "2026-12-25"] {
        let situation = mavie.situation(&format!("{day} 12:00"));
        assert!(matches!(situation, Planned(_)), "{day}: {situation:?}");
    }
    assert_eq!(mavie.situation("2026-12-28 12:00"), Comeback);
}

#[test]
fn an_owner_from_before_who_stays_away_still_gets_the_weekly_message() {
    let mut mavie = Mavie::stored("{}");
    let last = mavie.event("2026-12-24 09:00", AppOpened);
    let sent = mavie.alarms_until("2027-01-20 23:59", last.next_wake);
    let weekly = sent.iter().filter(|(_, it)| it.message == Message::Weekly);
    let weekly: Vec<_> = weekly.map(|(at, _)| at.as_str()).collect();
    assert_eq!(weekly, ["2027-01-07 10:30", "2027-01-14 10:30"]);
    // Two of its wordings speak of moving, which waits for the answer.
    let wordings = sent.iter().filter(|(_, it)| it.message == Message::Weekly);
    let wordings: Vec<_> = wordings.map(|(_, it)| it.wording).collect();
    assert_eq!(wordings, [2, 3]);
}
