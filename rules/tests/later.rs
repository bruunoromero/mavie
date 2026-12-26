//! Later: the owner can't move now. Mavie calls again after half an hour, and nothing is skipped.

mod common;

use common::{Mavie, answer, pick, set_day};
use mavie_rules::{
    Action::{CheckIn, EndLater, Later, Rest, SetOff, TakeBackSkip, UndoCheckIn},
    Answer::Skip,
    DayKind::{Home, Office},
    Event::{AlarmFired, PhoneGone, PhoneSaved},
    Habit::Movement,
    Message::{
        self, NudgeAfter, NudgeAfterLater, NudgeBefore, NudgeFirst, NudgeLast, NudgeOnTheWay,
    },
    Mood,
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    PushTrouble, Screen,
    Situation::{
        self, GetUp, HomeDay, Night, OfficeDay, OnTheWay, Planned, Question, Resting, Skipped,
        Started,
    },
    SubscriptionFingerprint, next_moment,
};
use std::time::Duration;

// The 25th is a Friday, a Home Day.
const DAY: &str = "2026-12-25";
const PHONE: SubscriptionFingerprint = SubscriptionFingerprint(1);

fn on(time: &str) -> String {
    format!("{DAY} {time}")
}

/// Mavie after the owner picked lunch, and every alarm until then came on time.
fn lunch_until(time: &str) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event(&on("08:00"), PhoneSaved(PHONE));
    let picked = mavie.owner(&on("09:00"), pick(Lunch));
    mavie.alarms_until(&on(time), picked.next_wake);
    mavie
}

/// The same, and then they asked for Later.
fn lunch_later(time: &str) -> Mavie {
    let mut mavie = lunch_until(time);
    mavie.owner(&on(time), Later);
    mavie
}

/// On the way since 19:30, after every nudge of the day, and then Later.
fn late_later(time: &str) -> Mavie {
    let mut mavie = Mavie::new();
    let opened = mavie.event(&on("09:00"), PhoneSaved(PHONE));
    mavie.alarms_until(&on("19:30"), opened.next_wake);
    mavie.owner(&on("19:30"), SetOff);
    mavie.owner(&on(time), Later);
    mavie
}

/// The nudges that would follow until midnight if the app is opened then.
fn rest(mavie: &Mavie, time: &str) -> Vec<(String, Message)> {
    let mut mavie = mavie.clone();
    let opened = mavie.event(&on(time), PhoneSaved(PHONE));
    mavie.nudges_of(DAY, opened)
}

fn times(mavie: &Mavie, time: &str) -> Vec<String> {
    rest(mavie, time).into_iter().map(|(at, _)| at).collect()
}

/// When the home says that Mavie comes back.
fn back(mavie: &Mavie, time: &str) -> Option<String> {
    let time = on(time);
    let back = mavie.screen(&time).calls_again_at(None, &mavie.now(&time));
    back.map(|back| back.strftime("%H:%M").to_string())
}

#[test]
fn the_remaining_nudges_come_half_an_hour_later_and_none_is_used_up() {
    let mut mavie = lunch_until("12:46");

    let told = mavie.owner(&on("12:46"), Later);

    assert_eq!(
        mavie.nudges_of(DAY, told),
        [
            ("13:16".to_owned(), NudgeAfterLater),
            ("13:26".to_owned(), NudgeAfter),
            ("13:36".to_owned(), NudgeLast),
        ]
    );
}

#[test]
fn one_more_comes_if_none_was_left_each_time_the_owner_asks() {
    let mut mavie = lunch_until("13:20");
    for (told, called) in [("13:20", "13:50"), ("13:52", "14:22"), ("14:30", "15:00")] {
        let told = mavie.owner(&on(told), Later);
        assert_eq!(
            mavie.nudges_of(DAY, told),
            [(called.to_owned(), NudgeAfterLater)]
        );
    }
}

#[test]
fn another_later_moves_what_is_left_again() {
    let mut mavie = lunch_later("12:46");
    mavie.event(&on("13:16"), AlarmFired);

    let told = mavie.owner(&on("13:20"), Later);

    assert_eq!(
        mavie.nudges_of(DAY, told),
        [
            ("13:50".to_owned(), NudgeAfterLater),
            ("14:00".to_owned(), NudgeLast)
        ]
    );
}

#[test]
fn a_repeated_request_changes_nothing() {
    let mut mavie = lunch_later("12:46");

    mavie.owner(&on("12:50"), Later);

    assert_eq!(back(&mavie, "12:50").unwrap(), "13:16");
    assert_eq!(times(&mavie, "12:51"), ["13:16", "13:26", "13:36"]);
}

#[test]
fn a_nudge_that_waited_for_a_late_alarm_does_not_interrupt_later() {
    let mut mavie = lunch_until("12:44");
    mavie.owner(&on("12:46"), Later);

    assert!(mavie.event(&on("12:47"), AlarmFired).pushes.is_empty());
    assert_eq!(times(&mavie, "12:48"), ["13:16", "13:26", "13:36"]);
}

#[test]
fn a_late_alarm_sends_only_the_newest_after_later_too() {
    let mut mavie = lunch_later("12:46");

    let late = mavie.event(&on("13:28"), AlarmFired).pushes;

    // The one before it never came, so this is the first after it.
    assert_eq!(late.len(), 1);
    assert_eq!(late[0].message, NudgeAfterLater);
    assert_eq!(late[0].useful_for, Duration::from_secs(8 * 60));
    assert_eq!(rest(&mavie, "13:29"), [("13:36".to_owned(), NudgeLast)]);
}

#[test]
fn the_home_waits_and_is_then_at_the_first_step() {
    let mut mavie = lunch_until("12:46");
    assert_eq!(mavie.situation(&on("12:46")), GetUp(Lunch));

    mavie.owner(&on("12:46"), Later);

    let kept = mavie.screen(&on("12:46"));
    for (at, expected) in [
        ("12:46", Situation::Later),
        ("13:15:59", Situation::Later),
        ("13:16", GetUp(Lunch)),
    ] {
        assert_eq!(kept.situation(&mavie.now(&on(at))), expected, "at {at}");
        assert_eq!(mavie.situation(&on(at)), expected, "at {at}");
    }
}

#[test]
fn a_later_that_ends_early_leaves_the_nudges_as_they_are() {
    let mut mavie = lunch_later("12:46");

    mavie.owner(&on("12:52"), EndLater);
    mavie.owner(&on("12:52"), EndLater);

    assert_eq!(mavie.situation(&on("12:52")), GetUp(Lunch));
    assert_eq!(times(&mavie, "12:52"), ["13:16", "13:26", "13:36"]);

    // The next Later is a new one.
    mavie.owner(&on("12:55"), Later);
    assert_eq!(mavie.situation(&on("12:55")), Situation::Later);
    assert_eq!(times(&mavie, "12:55"), ["13:25", "13:35", "13:45"]);
}

#[test]
fn a_later_on_the_way_leads_back_to_the_first_step() {
    // Called at 12:45, and at 12:58 while on the way.
    let mut mavie = lunch_until("12:46");
    mavie.owner(&on("12:48"), SetOff);
    assert_eq!(mavie.event(&on("12:58"), AlarmFired).pushes.len(), 1);

    let told = mavie.owner(&on("13:00"), Later);

    assert_eq!(mavie.situation(&on("13:00")), Situation::Later);
    assert_eq!(mavie.situation(&on("13:30")), GetUp(Lunch));
    // Neither setting off nor a Later used one up.
    assert_eq!(
        mavie.nudges_of(DAY, told),
        [
            ("13:30".to_owned(), NudgeAfterLater),
            ("13:40".to_owned(), NudgeLast)
        ]
    );
}

#[test]
fn setting_off_after_a_later_asks_about_arriving() {
    let mut mavie = lunch_later("12:46");
    mavie.event(&on("13:16"), AlarmFired);

    let left = mavie.owner(&on("13:18"), SetOff);

    assert_eq!(mavie.situation(&on("13:18")), OnTheWay);
    assert_eq!(
        mavie.nudges_of(DAY, left),
        [
            ("13:28".to_owned(), NudgeOnTheWay),
            ("13:38".to_owned(), NudgeOnTheWay)
        ]
    );
}

/// Set off for after work at 15:00, and put off then.
fn early_later(time: &str) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event(&on("08:00"), PhoneSaved(PHONE));
    mavie.owner(&on("09:00"), pick(AfterWork));
    mavie.owner(&on("15:00"), SetOff);
    mavie.owner(&on(time), Later);
    mavie
}

/// The nudges that the slot after work has by itself, once Mavie called before.
fn own_series() -> [(String, Message); 4] {
    [
        ("18:45".to_owned(), NudgeBefore),
        ("18:55".to_owned(), NudgeBefore),
        ("19:05".to_owned(), NudgeAfter),
        ("19:15".to_owned(), NudgeLast),
    ]
}

#[test]
fn an_early_start_that_a_later_interrupts_goes_on_after_it() {
    let mut mavie = early_later("15:05");

    // One call when it ends, and the slot keeps its own.
    assert_eq!(back(&mavie, "15:05").unwrap(), "15:35");
    let nudges = rest(&mavie, "15:06");
    assert_eq!(nudges[0], ("15:35".to_owned(), NudgeAfterLater));
    assert_eq!(nudges[1..], own_series());

    let kept = mavie.screen(&on("15:05"));
    for (at, expected, came) in [
        ("15:34:59", Situation::Later, false),
        // "Almost time" would be about the slot, hours later.
        ("15:35", GetUp(AfterWork), true),
        ("16:04:59", GetUp(AfterWork), true),
        ("16:05", Planned(AfterWork), false),
        ("18:45", GetUp(AfterWork), false),
        ("19:00", GetUp(AfterWork), true),
        ("20:00", Night, false),
    ] {
        let now = mavie.now(&on(at));
        for screen in [&kept, &mavie.screen(&on(at))] {
            assert_eq!(screen.situation(&now), expected, "at {at}");
            assert_eq!(screen.slot_came(&now), came, "at {at}");
        }
    }
    assert!(kept.promises_nudge(None, &mavie.now(&on("16:05"))));
    let next = kept.next_moment(&mavie.now(&on("15:35")));
    assert_eq!(mavie.local(Some(next)), on("16:05"));

    // Setting off again works as ever.
    mavie.alarms_until(&on("16:10"), Some(mavie.now(&on("15:35")).timestamp()));
    mavie.owner(&on("16:10"), SetOff);
    assert_eq!(mavie.situation(&on("16:10")), OnTheWay);
    assert_eq!(times(&mavie, "16:11"), ["18:45", "18:55", "19:05", "19:15"]);
}

#[test]
fn the_call_after_an_early_later_comes_once_and_only_while_it_helps() {
    let mut mavie = early_later("15:05");
    let mut late = mavie.clone();

    let called = mavie.event(&on("15:35"), AlarmFired).pushes;
    assert_eq!(called.len(), 1);
    assert_eq!(called[0].useful_for, Duration::from_secs(30 * 60));
    assert!(mavie.event(&on("15:35"), AlarmFired).pushes.is_empty());
    assert_eq!(rest(&mavie, "15:36"), own_series());

    // Another Later brings another one.
    mavie.owner(&on("15:40"), Later);
    assert_eq!(back(&mavie, "15:40").unwrap(), "16:10");
    assert_eq!(times(&mavie, "15:41")[0], "16:10");
    assert_eq!(times(&mavie, "15:41").len(), 5);

    assert!(late.event(&on("16:05"), AlarmFired).pushes.is_empty());
    assert_eq!(times(&late, "16:06"), ["18:45", "18:55", "19:05", "19:15"]);
}

#[test]
fn a_later_right_before_the_slot_after_an_early_one_uses_nothing_up() {
    // The first is over by a tap, but its call is still to come.
    let mut mavie = early_later("18:12");
    mavie.owner(&on("18:14"), EndLater);

    mavie.owner(&on("18:16"), Later);

    assert_eq!(times(&mavie, "18:16"), ["18:46", "18:56", "19:06", "19:16"]);
}

#[test]
fn a_nudge_does_not_ask_about_a_later_that_the_owner_ended() {
    let mut mavie = lunch_later("12:46");
    mavie.owner(&on("12:52"), EndLater);
    assert_eq!(rest(&mavie, "12:52")[0], ("13:16".to_owned(), NudgeAfter));

    let mut mavie = lunch_until("13:20");
    mavie.owner(&on("13:20"), Later);
    mavie.owner(&on("13:30"), EndLater);
    assert_eq!(rest(&mavie, "13:30"), [("13:50".to_owned(), NudgeLast)]);

    let mut mavie = early_later("15:05");
    mavie.owner(&on("15:10"), EndLater);
    assert_eq!(mavie.situation(&on("15:10")), GetUp(AfterWork));
    assert_eq!(rest(&mavie, "15:10")[0], ("15:35".to_owned(), NudgeAfter));
}

#[test]
fn a_later_that_ends_early_leaves_the_slot_where_it_was() {
    let mut mavie = lunch_later("12:46");
    mavie.owner(&on("12:50"), EndLater);
    let screen = mavie.screen(&on("12:50"));

    assert!(!screen.slot_came(&mavie.now(&on("12:50"))));
    assert!(screen.slot_came(&mavie.now(&on("13:00"))));
}

#[test]
fn mavie_offers_to_call_after_a_later_only_if_they_can() {
    let offers = |mavie: &Mavie, time: &str| {
        let now = mavie.now(&on(time));
        mavie.screen(&on(time)).can_call_later(None, &now)
    };
    let mavie = lunch_until("12:46");
    assert!(offers(&mavie, "12:46"));
    // Also when no nudge is left.
    assert!(offers(&mavie, "14:00"));
    let withdrawn = Some(PushTrouble::Withdrawn);
    let screen = mavie.screen(&on("12:46"));
    assert!(!screen.can_call_later(withdrawn, &mavie.now(&on("12:46"))));

    let mut gone = mavie.clone();
    gone.event(&on("12:46"), PhoneGone(PHONE));
    assert!(!offers(&gone, "12:46"));
    assert!(!offers(&Mavie::new(), "18:50"));

    // It agrees with what the home says afterwards, and the open app looks again when it changes.
    for (set_off, before, after) in [("09:40", "09:59", "10:00"), ("19:30", "23:29", "23:30")] {
        let mut mavie = Mavie::new();
        mavie.event(&on("08:00"), PhoneSaved(PHONE));
        mavie.owner(&on("09:00"), pick(AfterWork));
        mavie.owner(&on(set_off), SetOff);
        assert_ne!(offers(&mavie, before), offers(&mavie, after));
        for time in [before, after] {
            let mut told = mavie.clone();
            told.owner(&on(time), Later);
            assert_eq!(offers(&mavie, time), back(&told, time).is_some(), "{time}");
        }
        let next = mavie
            .screen(&on(before))
            .next_moment(&mavie.now(&on(before)));
        assert_eq!(mavie.local(Some(next)), on(after));
    }
}

#[test]
fn another_slot_ends_later_and_what_it_moved() {
    let mut mavie = lunch_later("12:46");

    // The slot that the day already goes by is no other one.
    mavie.owner(&on("12:47"), pick(Lunch));
    assert_eq!(mavie.situation(&on("12:47")), Situation::Later);

    mavie.owner(&on("12:48"), pick(AfterWork));
    assert_eq!(mavie.situation(&on("12:48")), Planned(AfterWork));
    assert_eq!(times(&mavie, "12:48"), ["18:45", "18:55", "19:05", "19:15"]);

    mavie.owner(&on("12:49"), pick(Lunch));
    assert_eq!(mavie.situation(&on("12:49")), GetUp(Lunch));
    assert_eq!(times(&mavie, "12:49"), ["12:55", "13:05", "13:15"]);
}

#[test]
fn a_skip_or_a_check_in_ends_later_and_its_nudges() {
    let mut mavie = lunch_later("12:46");
    mavie.owner(&on("12:50"), answer(Skip));
    assert_eq!(mavie.situation(&on("12:50")), Skipped);
    assert!(rest(&mavie, "12:50").is_empty());
    mavie.owner(&on("12:51"), TakeBackSkip);
    assert_eq!(mavie.situation(&on("12:51")), Question);

    let mut mavie = lunch_later("12:46");
    mavie.owner(&on("12:50"), CheckIn(Movement));
    assert_eq!(mavie.situation(&on("12:50")), Started);
    assert!(rest(&mavie, "12:50").is_empty());
    // Undoing it brings back what is still ahead, but no Later.
    mavie.owner(&on("13:20"), UndoCheckIn(Movement));
    assert_eq!(mavie.situation(&on("13:20")), GetUp(Lunch));
    assert_eq!(times(&mavie, "13:20"), ["13:26", "13:36"]);

    let mut mavie = lunch_later("12:46");
    mavie.owner(&on("12:50"), CheckIn(Movement));
    mavie.owner(&on("12:51"), UndoCheckIn(Movement));
    assert_eq!(mavie.situation(&on("12:51")), GetUp(Lunch));
}

#[test]
fn not_feeling_well_covers_later() {
    let mut mavie = lunch_later("12:46");

    mavie.owner(&on("12:50"), Rest);

    assert_eq!(mavie.situation(&on("12:50")), Resting);
    assert_eq!(mavie.situation(&on("13:16")), Resting);
    assert!(rest(&mavie, "12:50").is_empty());
    assert_eq!(back(&mavie, "12:50"), None);

    mavie.owner(&on("12:52"), TakeBackSkip);
    assert_eq!(mavie.situation(&on("12:52")), Situation::Later);
    assert_eq!(times(&mavie, "12:52"), ["13:16", "13:26", "13:36"]);

    // Who then asks for Later means to move after all.
    mavie.owner(&on("13:40"), Rest);
    mavie.owner(&on("13:41"), Later);
    assert_eq!(mavie.situation(&on("13:41")), Situation::Later);
}

#[test]
fn an_office_day_only_matters_more_than_later() {
    let mut mavie = lunch_later("12:46");
    mavie.owner(&on("12:50"), set_day(DAY, Office));
    assert_eq!(mavie.situation(&on("12:50")), OfficeDay);

    mavie.owner(&on("12:51"), set_day(DAY, Home));

    assert_eq!(mavie.situation(&on("12:51")), Situation::Later);
}

#[test]
fn a_day_without_a_slot_can_have_a_later_too() {
    // On the way for the last slot, the day became an Office Day by mistake.
    let mut mavie = Mavie::new();
    mavie.owner(&on("18:50"), SetOff);
    mavie.owner(&on("19:20"), set_day(DAY, Office));
    mavie.owner(&on("19:21"), set_day(DAY, Home));
    assert_eq!(mavie.situation(&on("19:21")), OnTheWay);

    let told = mavie.owner(&on("19:22"), Later);

    assert_eq!(mavie.situation(&on("19:22")), Situation::Later);
    assert_eq!(mavie.nudges_of(DAY, told)[0].0, "19:52");
    assert_eq!(mavie.situation(&on("19:52")), GetUp(AfterWork));

    // Without one, there is still no slot.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-28 19:30", set_day("2026-12-28", Home));
    assert_eq!(mavie.situation("2026-12-28 19:31"), HomeDay);
}

#[test]
fn mavie_stays_up_for_the_nudges_and_half_an_hour_more() {
    let mut mavie = lunch_until("13:20");
    mavie.owner(&on("13:30"), pick(AfterWork));
    let picked = mavie.event(&on("13:31"), PhoneSaved(PHONE));
    mavie.alarms_until(&on("19:06"), picked.next_wake);
    // One is left after this one, and one more could be asked for.
    mavie.owner(&on("19:14"), Later);
    mavie.event(&on("19:44"), AlarmFired);
    mavie.owner(&on("19:50"), Later);

    let kept = mavie.screen(&on("19:50"));
    for (at, expected, mood) in [
        ("20:00", Situation::Later, Mood::Ready),
        ("20:20", GetUp(AfterWork), Mood::Ready),
        ("20:49:59", GetUp(AfterWork), Mood::Ready),
        ("20:50", Night, Mood::Asleep),
    ] {
        let now = mavie.now(&on(at));
        assert_eq!(kept.situation(&now), expected, "at {at}");
        assert_eq!(kept.mood(&now), mood, "at {at}");
    }
    assert_eq!(times(&mavie, "19:51"), ["20:20"]);
    // It stays the same once that one went out.
    assert_eq!(mavie.situation(&on("20:49")), GetUp(AfterWork));
    assert_eq!(mavie.situation(&on("20:50")), Night);
}

#[test]
fn mavie_stays_up_until_after_the_last_of_several_nudges() {
    let mut mavie = Mavie::new();
    mavie.owner(&on("09:00"), pick(AfterWork));
    // Two are still to come, and then wait once more.
    mavie.owner(&on("19:01"), Later);
    mavie.owner(&on("19:20"), EndLater);
    mavie.owner(&on("19:30"), Later);

    assert_eq!(times(&mavie, "19:31"), ["20:00", "20:10"]);
    assert_eq!(mavie.situation(&on("20:39")), GetUp(AfterWork));
    assert_eq!(mavie.situation(&on("20:40")), Night);
}

#[test]
fn an_open_app_looks_again_at_each_of_these_moments() {
    let mavie = late_later("21:10");
    let screen = mavie.screen(&on("21:10"));
    let next = |time: &str| {
        let next = screen.next_moment(&mavie.now(&on(time)));
        mavie.local(Some(next))
    };

    assert_eq!(next("21:10"), on("21:40"));
    assert_eq!(next("21:40"), on("22:10"));
    // Then as without a screen.
    let after = mavie.now(&on("22:10"));
    assert_eq!(screen.next_moment(&after), next_moment(&after));
    // One that comes sooner still counts.
    let mavie = lunch_later("12:46");
    let now = mavie.now(&on("12:46"));
    let next = mavie.screen(&on("12:46")).next_moment(&now);
    assert_eq!(mavie.local(Some(next)), on("13:00"));
}

#[test]
fn nothing_is_moved_into_the_silent_hours() {
    let mut mavie = late_later("23:40");
    let told = mavie.event(&on("23:41"), PhoneSaved(PHONE));

    // The next push is the next day's question.
    assert_eq!(mavie.local(told.next_wake), "2026-12-26 10:30");
    assert_eq!(back(&mavie, "23:41"), None);
    // The owner can still go when it is over.
    assert_eq!(mavie.situation(&on("23:41")), Situation::Later);
    mavie.owner(&on("23:50"), EndLater);
    assert_eq!(mavie.situation(&on("23:50")), GetUp(AfterWork));
    assert_eq!(mavie.situation("2026-12-26 00:39"), GetUp(AfterWork));
    assert_eq!(mavie.situation("2026-12-26 00:40"), Night);

    // In the morning, only the call that would come too early is dropped.
    let mut mavie = Mavie::new();
    mavie.event(&on("08:00"), PhoneSaved(PHONE));
    mavie.owner(&on("09:00"), pick(BeforeWork));
    mavie.owner(&on("09:40"), SetOff);
    let told = mavie.owner(&on("09:45"), Later);
    assert_eq!(back(&mavie, "09:45"), None);
    assert_eq!(
        mavie.nudges_of(DAY, told),
        [
            ("10:45".to_owned(), NudgeFirst),
            ("10:55".to_owned(), NudgeBefore),
            ("11:05".to_owned(), NudgeAfter),
            ("11:15".to_owned(), NudgeLast),
        ]
    );
    assert_eq!(mavie.situation(&on("10:15")), GetUp(BeforeWork));
}

#[test]
fn a_late_alarm_sends_nothing_in_the_silent_hours() {
    let mut mavie = late_later("23:25");
    let on_time = mavie.clone().event(&on("23:55"), AlarmFired).pushes;
    assert_eq!(on_time.len(), 1);
    // No phone may get it after midnight either.
    assert_eq!(on_time[0].useful_for, Duration::from_secs(5 * 60));

    let late = mavie.event("2026-12-26 00:02", AlarmFired);

    assert!(late.pushes.is_empty());
    assert_eq!(mavie.local(late.next_wake), "2026-12-26 10:30");
}

#[test]
fn mavie_says_when_they_come_back_only_if_they_do() {
    let mut mavie = lunch_until("12:46");
    assert_eq!(back(&mavie, "12:46"), None);
    mavie.owner(&on("12:46"), Later);
    assert_eq!(back(&mavie, "12:46").unwrap(), "13:16");
    assert_eq!(back(&mavie, "13:15").unwrap(), "13:16");
    assert_eq!(back(&mavie, "13:16"), None);

    // The app warns that this device no longer allows pushes.
    let now = mavie.now(&on("12:50"));
    let screen = mavie.screen(&on("12:50"));
    let withdrawn = Some(PushTrouble::Withdrawn);
    assert_eq!(screen.calls_again_at(withdrawn, &now), None);

    mavie.event(&on("12:51"), PhoneGone(PHONE));
    assert_eq!(back(&mavie, "12:51"), None);

    let mut without_phone = Mavie::new();
    without_phone.owner(&on("09:00"), pick(Lunch));
    without_phone.owner(&on("12:46"), Later);
    assert_eq!(back(&without_phone, "12:46"), None);
    assert_eq!(without_phone.situation(&on("12:46")), Situation::Later);
}

#[test]
fn it_belongs_to_its_moment_and_its_day_wherever_the_phone_is() {
    let mut mavie = lunch_later("12:46");

    // An hour further west.
    mavie.travel_to("America/Manaus");
    assert_eq!(back(&mavie, "11:50").unwrap(), "12:16");
    assert_eq!(times(&mavie, "11:50"), ["12:16", "12:26", "12:36"]);

    // Already the next day there.
    mavie.travel_to("Asia/Tokyo");
    assert_eq!(mavie.situation("2026-12-26 09:00"), Question);
}

#[test]
fn a_fresh_screen_tells_whether_it_was_saved() {
    let mut mavie = lunch_until("12:46");
    let tapped = mavie.now(&on("12:46"));
    assert!(mavie.screen(&on("12:46")).lacks(&Later, &tapped));
    assert!(!mavie.screen(&on("12:46")).lacks(&EndLater, &tapped));

    mavie.owner(&on("12:46"), Later);
    assert!(!mavie.screen(&on("12:47")).lacks(&Later, &tapped));
    assert!(mavie.screen(&on("12:47")).lacks(&EndLater, &tapped));

    mavie.owner(&on("12:47"), EndLater);
    assert!(mavie.screen(&on("12:47")).lacks(&Later, &tapped));
    assert!(!mavie.screen(&on("12:47")).lacks(&EndLater, &tapped));

    // One that ran out by the clock is not the next one.
    let mut mavie = lunch_later("12:46");
    let again = mavie.now(&on("13:20"));
    assert!(mavie.screen(&on("13:20")).lacks(&Later, &again));
    mavie.owner(&on("13:20"), Later);
    assert!(!mavie.screen(&on("13:20")).lacks(&Later, &again));
    // Nor does the time that passes until the answer comes matter.
    assert!(!mavie.screen(&on("14:30")).lacks(&Later, &again));

    // What matters more hides a Later, and then nothing proves that it is missing.
    let mut office = mavie.clone();
    mavie.owner(&on("13:21"), CheckIn(Movement));
    office.owner(&on("13:21"), set_day(DAY, Office));
    for mavie in [mavie, office] {
        assert!(!mavie.screen(&on("13:21")).lacks(&Later, &again));
    }
}

#[test]
fn the_screen_of_an_older_backend_knows_no_later() {
    let mavie = lunch_later("12:46");
    let mut older = serde_json::to_value(mavie.screen(&on("12:50"))).unwrap();
    older.as_object_mut().unwrap().remove("meeting").unwrap();
    let older: Screen = serde_json::from_value(older).unwrap();

    assert_eq!(older.situation(&mavie.now(&on("12:50"))), GetUp(Lunch));
}

#[test]
fn what_is_stored_and_sent_still_calls_it_a_meeting() {
    let name = |action| serde_json::to_value(action).unwrap();
    assert_eq!(name(Later), "in_meeting");
    assert_eq!(name(EndLater), "end_meeting");
    let message = serde_json::to_value(NudgeAfterLater).unwrap();
    assert_eq!(message, "nudge_after_meeting");

    // An early one whose call went out, as an older version stored it.
    let stored = serde_json::json!({
        "answers": { DAY: { "slot": "after_work" } },
        "meeting": {
            "day": DAY,
            "slot": "after_work",
            "told_at": "2026-12-25T18:05:00Z",
            "first_nudge": null,
        },
        "nudges": { "sent": [{
            "day": DAY,
            "slot": "after_work",
            "place": { "after_early_meeting": "2026-12-25T18:35:00Z" },
        }] },
    });
    let mavie = Mavie::stored(&stored.to_string());
    assert_eq!(mavie.situation(&on("15:10")), Situation::Later);
    assert_eq!(rest(&mavie, "15:34"), own_series());
    let screen = serde_json::to_value(mavie.screen(&on("15:10"))).unwrap();
    assert_eq!(screen["meeting"]["back_at"], "2026-12-25T18:35:00Z");
    let state = mavie.clone().owner(&on("15:10"), Later).state;
    let state = serde_json::to_value(state).unwrap();
    assert_eq!(state["meeting"]["told_at"], "2026-12-25T18:05:00Z");
}
