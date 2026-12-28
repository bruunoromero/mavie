//! On Vacation Mavie leaves the owner alone, and forgets nothing that they come back to.

use crate::common;

use common::{
    Mavie, SAO_PAULO, TOKYO, answer, ate, clock, day, go_until, pick, set_day, write_fuel,
};
use jiff::{Timestamp, ToSpan, civil::Date};
use mavie_rules::{
    Action::{self, AddBottle, CheckIn, EndVacation, Later, SetOff, Shrink, UndoCheckIn},
    Answer::Skip,
    BottleResponse::{First, More},
    DayKind::{Home, Office},
    Event::{AlarmFired, AppOpened},
    Habit::Movement,
    InBloom, MealAnswer, Message, Mood,
    MovementSlot::{AfterWork, Lunch},
    Setting,
    Situation::{self, GetUp, HomeDay, OfficeDay, OnTheWay, Planned, Question, Started, Vacation},
};

// The 24th of December is a Thursday, and so an Office Day. Fridays, Saturdays, Sundays and
// Tuesdays are Home Days.

/// Mavie since the 24th, with a Vacation from noon of the 25th until the 29th.
fn away() -> Mavie {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 09:00", AppOpened);
    mavie.owner("2026-12-25 12:00", go_until("2026-12-29"));
    mavie
}

const AWAY: Situation = Vacation(Date::constant(2026, 12, 29));

/// What goes out from `wake` until then, if every alarm is on time.
fn sent(mavie: &mut Mavie, wake: Option<Timestamp>, until: &str) -> Vec<(String, Message)> {
    let sent = mavie.alarms_until(until, wake).into_iter();
    sent.map(|(at, push)| (at, push.message)).collect()
}

#[test]
fn nothing_is_sent_from_turning_it_on_until_the_day_back() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 11:00", pick(Lunch));

    let away = mavie.owner("2026-12-25 12:00", go_until("2026-12-27"));

    assert!(away.pushes.is_empty());
    let sent = sent(&mut mavie, away.next_wake, "2026-12-27 12:00");
    assert_eq!(sent, [("2026-12-27 10:30".to_owned(), Message::Question)]);
}

#[test]
fn neither_late_or_repeated_alarms_nor_another_time_zone_bring_anything() {
    // All of it is planned, or due already.
    for going in [
        "10:00", "12:44", "12:45", "13:16", "17:01", "21:59", "22:20",
    ] {
        let mut mavie = Mavie::new();
        mavie.owner("2026-12-25 09:00", pick(Lunch));
        let going = format!("2026-12-25 {going}");
        let away = mavie.owner(&going, go_until("2026-12-28"));
        assert!(away.pushes.is_empty());
        let start = mavie.now(&going);
        let back = day("2026-12-28");
        for zone in [SAO_PAULO, TOKYO, "Pacific/Auckland", "America/New_York"] {
            mavie.travel_to(zone);
            let tz = mavie.zone().clone();
            for minutes in (0..2 * 24 * 60).step_by(17) {
                let now = (&start + minutes.minutes())
                    .timestamp()
                    .to_zoned(tz.clone());
                if now.date() < back {
                    let outcome = mavie.event_at(&now, AlarmFired);
                    assert_eq!(outcome.pushes, [], "{now} in {zone} after {going}");
                }
            }
        }
    }
}

#[test]
fn it_goes_on_for_whoever_travels_back_to_the_day_before_it_began() {
    let mut mavie = Mavie::new();
    mavie.travel_to(TOKYO);
    mavie.owner("2026-12-25 09:00", go_until("2026-12-28"));

    mavie.travel_to(SAO_PAULO);

    let there = "2026-12-24 21:30";
    assert_eq!(mavie.situation(there), Vacation(day("2026-12-28")));
    let opened = mavie.event(there, AppOpened);
    let sent = sent(&mut mavie, opened.next_wake, "2026-12-28 09:00");
    assert_eq!(sent, []);

    // It only just began, wherever that was.
    mavie.owner(there, EndVacation);
    assert_eq!(mavie.situation(there), Situation::Night);
    assert_eq!(mavie.situation("2026-12-25 09:00"), Question);
}

#[test]
fn it_ends_by_itself_at_the_start_of_the_day_back() {
    let mavie = away();

    assert_eq!(mavie.situation("2026-12-29 03:59"), AWAY);
    assert_ne!(mavie.situation("2026-12-29 04:01"), AWAY);
    assert_eq!(
        mavie.screen("2026-12-29 09:00").day_back(),
        day("2027-01-05")
    );

    // Where the phone is.
    let mut mavie = away();
    mavie.travel_to(TOKYO);
    assert_eq!(mavie.situation("2026-12-29 03:59"), AWAY);
    assert_ne!(mavie.situation("2026-12-29 09:00"), AWAY);
}

#[test]
fn the_question_is_back_that_morning() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 09:00", AppOpened);
    mavie.owner("2026-12-25 12:00", go_until("2026-12-27"));

    assert_eq!(mavie.situation("2026-12-27 09:00"), Question);
}

#[test]
fn the_morning_push_comes_after_a_vacation_of_any_length() {
    for back in ["2026-12-26", "2027-01-30", "2027-07-02", "2027-12-25"] {
        let mut mavie = Mavie::new();
        let away = mavie.owner("2026-12-25 12:00", go_until(back));

        let sent = mavie.alarms_until(&format!("{back} 10:30"), away.next_wake);

        assert_eq!(sent.len(), 1, "{back}");
        assert_eq!(sent[0].0, format!("{back} 10:30"));
    }
}

#[test]
fn so_do_the_first_pushes_of_a_day_back_without_a_question() {
    // An Office Day has only the other habits.
    for back in ["2026-12-31", "2027-01-06"] {
        let mut mavie = Mavie::new();
        let away = mavie.owner("2026-12-25 12:00", go_until(back));
        let sent = sent(&mut mavie, away.next_wake, &format!("{back} 13:00"));
        assert_eq!(sent, [(format!("{back} 13:00"), Message::WaterMidday)]);
    }
}

#[test]
fn no_weekly_message_comes_where_the_day_back_is_still_ahead() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-04 12:00", CheckIn(Movement));
    // Without any use of the app for more than two weeks.
    mavie.travel_to(TOKYO);
    let away = mavie.owner("2026-12-05 23:30", go_until("2027-01-16"));
    let wake = away.next_wake.unwrap();
    assert_eq!(mavie.local(Some(wake)), "2027-01-16 10:30");

    mavie.travel_to(SAO_PAULO);
    let there = mavie.local(Some(wake));
    assert_eq!(there, "2027-01-15 22:30");
    assert_eq!(mavie.event(&there, AlarmFired).pushes, []);
}

#[test]
fn whoever_is_back_early_goes_by_a_slot_that_is_still_ahead() {
    let back_at = |time: &str| {
        let mut mavie = Mavie::new();
        // Lunch is the Usual Slot.
        mavie.owner("2026-12-24 09:00", pick(Lunch));
        mavie.owner("2026-12-24 12:00", go_until("2026-12-29"));
        let time = format!("2026-12-26 {time}");
        let back = mavie.owner(&time, EndVacation);
        assert!(back.pushes.is_empty(), "nothing at once");
        let situation = mavie.situation(&time);
        let slot = mavie.screen(&time).unanswered_slot;
        let sent = mavie.alarms_until("2026-12-27 03:59", back.next_wake);
        let sent: Vec<_> = sent
            .into_iter()
            .map(|(at, _)| at[11..].to_owned())
            .collect();
        (situation, slot, sent.join(" "))
    };

    let (now, slot, sent) = back_at("09:00");
    assert_eq!((now, slot), (Question, Some(Lunch)));
    assert!(
        sent.starts_with("10:30 12:45 12:55 13:05 13:15 17:00"),
        "{sent}"
    );

    let (now, slot, sent) = back_at("12:50");
    assert_eq!((now, slot), (GetUp(Lunch), Some(Lunch)));
    assert!(sent.starts_with("12:55 13:05 13:15 17:00"), "{sent}");

    let (now, slot, sent) = back_at("13:01");
    assert_eq!((now, slot), (Question, Some(AfterWork)));
    assert_eq!(sent, "17:00 18:45 18:55 19:05 19:15 21:00 22:00");

    let (now, slot, sent) = back_at("19:30");
    assert_eq!((now, slot), (HomeDay, None));
    assert_eq!(sent, "21:00 22:00");

    let (now, _, sent) = back_at("23:00");
    assert_eq!((now, &sent[..]), (Situation::Night, ""));
}

#[test]
fn turned_off_on_the_day_it_began_it_never_was() {
    let lives: [&[(&str, Action)]; 5] = [
        &[],
        &[("12:00", pick(Lunch))],
        &[("12:00", pick(Lunch)), ("12:50", Later)],
        // The Meal Question and the water of the evening wait for a Later that then ended.
        &[("20:50", Later), ("21:05", answer(Skip))],
        &[("21:50", Later), ("22:05", answer(Skip))],
    ];
    let times = [
        "09:00", "10:29", "12:40", "12:51", "13:06", "18:50", "20:56", "21:06", "21:10", "22:06",
        "22:10",
    ];
    for steps in lives {
        for (number, going) in times.iter().enumerate() {
            if steps.iter().any(|(at, _)| at > going) {
                continue;
            }
            for back in &times[number..] {
                let live = |goes: bool| {
                    let mut mavie = Mavie::new();
                    let opened = mavie.event("2026-12-25 08:00", AppOpened);
                    let mut wake = opened.next_wake;
                    let mut steps = steps.to_vec();
                    if goes {
                        steps.push((*going, go_until("2026-12-29")));
                    }
                    steps.sort_by_key(|(at, _)| *at);
                    for (at, action) in steps.into_iter().filter(|(at, _)| at <= back) {
                        let at = format!("2026-12-25 {at}");
                        mavie.alarms_until(&at, wake);
                        wake = mavie.owner(&at, action).next_wake;
                    }
                    let at = format!("2026-12-25 {back}");
                    mavie.alarms_until(&at, wake);
                    let end = if goes {
                        mavie.owner(&at, EndVacation)
                    } else {
                        mavie.event(&at, AppOpened)
                    };
                    let screen = mavie.screen(&at);
                    let sent = mavie.alarms_until("2026-12-26 12:00", end.next_wake);
                    let sent: Vec<_> = sent.into_iter().map(|(at, _)| at).collect();
                    (screen, sent)
                };
                let with_it = live(true);
                let without = live(false);
                assert_eq!(with_it, without, "{steps:?}, from {going} to {back}");
            }
        }
    }
}

#[test]
fn a_time_for_meals_that_changes_meanwhile_holds() {
    let live = |goes: bool, meals_at: &str, set_at: &str, back: &str| {
        let day = "2026-12-24";
        let mut mavie = Mavie::new();
        let set = |at| Action::Set(Setting::MealsAt(clock(at)));
        let mut wake = mavie.owner("2026-12-24 08:00", set("23:00")).next_wake;
        let going = goes.then(|| ("19:00", go_until("2026-12-29")));
        for (at, action) in going.into_iter().chain([(set_at, set(meals_at))]) {
            let at = format!("{day} {at}");
            mavie.alarms_until(&at, wake);
            wake = mavie.owner(&at, action).next_wake;
        }
        let back = format!("{day} {back}");
        mavie.alarms_until(&back, wake);
        let last = if goes {
            EndVacation
        } else {
            AddBottle {
                day: self::day(day),
                makes: 1,
            }
        };
        let last = mavie.owner(&back, last);
        let sent = mavie
            .alarms_until("2026-12-25 03:59", last.next_wake)
            .into_iter();
        let meals = sent.filter(|(_, push)| push.message == Message::Meals);
        meals.map(|(at, _)| at[11..].to_owned()).collect::<Vec<_>>()
    };
    for (meals_at, set_at, back, asked) in [
        // It went by.
        ("22:00", "19:01", "22:05", None),
        ("22:00", "19:01", "21:30", Some("22:00")),
        ("23:10", "19:01", "23:05", Some("23:10")),
        // Already over when it was set, so today keeps the time from before.
        ("22:00", "22:10", "22:20", Some("23:00")),
    ] {
        let with_it = live(true, meals_at, set_at, back);
        assert_eq!(
            with_it,
            Vec::from_iter(asked),
            "{meals_at} at {set_at}, {back}"
        );
        assert_eq!(with_it, live(false, meals_at, set_at, back));
    }
}

#[test]
fn a_late_alarm_brings_nothing_whose_time_went_by_meanwhile() {
    for (going, back) in [
        ("2026-12-25 20:50", "2026-12-25 21:01"),
        ("2026-12-25 21:50", "2026-12-25 22:01"),
        ("2026-12-24 12:00", "2026-12-26 13:01"),
    ] {
        let mut mavie = Mavie::new();
        mavie.owner(going, pick(AfterWork));
        mavie.owner(going, go_until("2026-12-29"));
        mavie.owner(back, EndVacation);

        let late = mavie.event(back, AlarmFired);

        assert_eq!(late.pushes, [], "{back}");
    }
}

#[test]
fn any_day_from_tomorrow_up_to_a_year_ahead_can_be_the_day_back() {
    for (back, works) in [
        ("2026-12-24", false),
        ("2026-12-25", false),
        ("2026-12-26", true),
        ("2027-12-25", true),
        ("2027-12-26", false),
    ] {
        let mut mavie = Mavie::new();
        let screen = mavie.screen("2026-12-25 12:00");
        assert_eq!(screen.days_back().contains(&day(back)), works, "{back}");

        mavie.owner("2026-12-25 12:00", go_until(back));

        let screen = mavie.screen("2026-12-25 12:00");
        assert_eq!(screen.is_on_vacation(), works, "{back}");
    }
}

#[test]
fn a_week_from_today_is_suggested() {
    let screen = Mavie::new().screen("2026-12-25 12:00");

    assert_eq!(screen.day_back(), day("2027-01-01"));
    assert!(!screen.is_on_vacation());
}

#[test]
fn the_day_back_can_be_changed_meanwhile() {
    let mut mavie = away();

    // The limits go by the day of the change.
    for (back, stands) in [
        ("2026-12-27", "2026-12-29"),
        ("2027-12-28", "2026-12-29"),
        ("2027-01-02", "2027-01-02"),
        ("2026-12-28", "2026-12-28"),
    ] {
        mavie.owner("2026-12-27 12:00", go_until(back));
        let screen = mavie.screen("2026-12-27 12:00");
        assert!(screen.is_on_vacation());
        assert_eq!(screen.day_back(), day(stands), "after {back}");
    }
    let last = mavie.event("2026-12-27 12:01", AppOpened);
    let sent = sent(&mut mavie, last.next_wake, "2026-12-28 13:00");
    assert_eq!(
        sent,
        [("2026-12-28 13:00".to_owned(), Message::WaterMidday)]
    );
}

#[test]
fn repeated_requests_change_nothing() {
    let mut mavie = away();
    let twice = |mavie: &mut Mavie, action: Action| {
        let once = mavie.owner("2026-12-27 12:00", action.clone());
        let again = mavie.owner("2026-12-27 12:01", action);
        let json = |it| serde_json::to_string(it).unwrap();
        assert_eq!(json(&once.state), json(&again.state));
        assert_eq!(once.next_wake, again.next_wake);
    };
    twice(&mut mavie, go_until("2026-12-30"));
    twice(&mut mavie, EndVacation);
    assert_eq!(mavie.situation("2026-12-27 12:01"), Question);
}

#[test]
fn another_one_can_follow_also_on_the_same_day() {
    let mut mavie = away();
    mavie.owner("2026-12-27 12:00", EndVacation);

    mavie.owner("2026-12-27 13:00", go_until("2026-12-31"));
    let again = Vacation(day("2026-12-31"));
    assert_eq!(mavie.situation("2026-12-27 13:00"), again);

    // Only that one never was.
    mavie.owner("2026-12-27 13:10", EndVacation);
    assert_eq!(mavie.situation("2026-12-27 13:10"), Question);
    assert_eq!(mavie.situation("2026-12-28 09:00"), OfficeDay);
}

#[test]
fn it_covers_whatever_the_day_was_and_ends_nothing() {
    let office = || set_day("2026-12-25", Office);
    let days: [(&[Action], Situation); 6] = [
        (&[], Question),
        (&[pick(AfterWork)], Planned(AfterWork)),
        (&[SetOff], OnTheWay),
        (&[Shrink], Situation::Tiny),
        (&[Later], Situation::Later),
        (&[answer(Skip)], Situation::Skipped),
    ];
    let at = "2026-12-25 12:00";
    for (before, situation) in days {
        // Before it, or from a screen that doesn't know of it.
        for is_first in [true, false] {
            let mut mavie = Mavie::new();
            if !is_first {
                mavie.owner(at, go_until("2026-12-29"));
            }
            for action in before {
                mavie.owner(at, action.clone());
            }
            if is_first {
                mavie.owner(at, go_until("2026-12-29"));
            }
            assert_eq!(mavie.situation(at), AWAY, "{before:?}");

            mavie.owner(at, EndVacation);
            assert_eq!(mavie.situation(at), situation, "{before:?}");
        }
    }
    let mut mavie = away();
    mavie.owner(at, office());
    assert_eq!(mavie.situation(at), AWAY);
    mavie.owner(at, set_day("2026-12-25", Home));
    // Mavie is up in the day.
    assert_eq!(mavie.screen(at).mood(&mavie.now(at)), Mood::Ready);
}

#[test]
fn a_check_in_counts_as_ever_and_ends_nothing() {
    let mut mavie = away();
    let at = "2026-12-26 12:00";
    let tapped = mavie.now(at);

    mavie.owner(at, CheckIn(Movement));

    assert_eq!(mavie.situation(at), Started);
    let screen = mavie.screen(at);
    assert!(
        screen
            .celebration(&CheckIn(Movement), &tapped, &tapped)
            .is_some()
    );
    assert_eq!(screen.flowers(), [true]);
    assert_eq!(screen.opened_today(), Some(InBloom::Open(1)));
    assert!(screen.is_on_vacation());
    // Nothing else comes back with it.
    let late = "2026-12-26 22:30";
    assert_eq!(mavie.screen(late).meals(&mavie.now(late)), None);
    assert_eq!(mavie.screen(late).bottles_target(), None);

    assert_eq!(mavie.situation("2026-12-27 12:00"), AWAY);
    mavie.owner(at, UndoCheckIn(Movement));
    assert_eq!(mavie.situation(at), AWAY);
}

#[test]
fn mavie_sleeps_at_night_and_nothing_keeps_them_up() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 19:50", Later);
    let late = "2026-12-25 20:10";
    let mood = |mavie: &Mavie, at| mavie.screen(at).mood(&mavie.now(at));
    assert_eq!(mood(&mavie, late), Mood::Ready);

    mavie.owner("2026-12-25 19:51", go_until("2026-12-29"));

    assert_eq!(mood(&mavie, "2026-12-25 19:59"), Mood::Ready);
    assert_eq!(mood(&mavie, late), Mood::Asleep);
    assert_eq!(mavie.situation(late), AWAY);
    assert_eq!(mood(&mavie, "2026-12-26 09:00"), Mood::Ready);
}

#[test]
fn the_home_asks_nothing() {
    let mut mavie = away();
    let evening = "2026-12-26 21:00";
    mavie.owner(evening, write_fuel(1, "Serra"));
    let (screen, now) = (mavie.screen(evening), mavie.now(evening));

    assert_eq!(screen.meals(&now), None);
    assert_eq!(screen.way_to_meals(&now), None);
    assert_eq!(screen.different_days(&now), []);
    assert_eq!(screen.slots_to_change_to(&now), []);
    assert!(!screen.promises_nudge(None, &now));
    // The owner's own words stay.
    assert_eq!(screen.note_of_day(&now), Some("Serra"));
}

#[test]
fn the_bottle_says_only_how_many_there_were() {
    let mut mavie = away();
    let at = "2026-12-26 12:00";
    let drink = |mavie: &mut Mavie, makes| {
        let day = day("2026-12-26");
        let add = AddBottle { day, makes };
        mavie.owner(at, add.clone());
        let screen = mavie.screen(at);
        assert_eq!((screen.bottles, screen.bottles_target()), (makes, None));
        screen.bottle_response(&add).unwrap()
    };

    // Two are the target, which Mavie doesn't speak of.
    assert_eq!(drink(&mut mavie, 1), First);
    assert_eq!(drink(&mut mavie, 2), More);
    assert_eq!(drink(&mut mavie, 3), More);
    assert_eq!(mavie.screen("2026-12-29 12:00").bottles_target(), Some(2));
}

#[test]
fn the_hill_has_no_buds() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 12:00", CheckIn(Movement));
    assert_eq!(mavie.screen("2026-12-25 12:00").flowers().len(), 3);

    mavie.owner("2026-12-25 12:00", go_until("2027-01-01"));

    assert_eq!(mavie.screen("2026-12-25 12:00").flowers(), [true]);
    let words = |at| mavie.screen(at).in_bloom();
    assert_eq!(words("2026-12-25 12:00"), Some(InBloom::Open(1)));
    // Another week, in which there is nothing to say.
    assert!(mavie.screen("2026-12-28 12:00").flowers().is_empty());
    assert_eq!(words("2026-12-28 12:00"), None);
    assert_eq!(words("2027-01-01 12:00"), Some(InBloom::Room(3)));
}

#[test]
fn a_fresh_screen_tells_whether_it_was_saved() {
    let mut mavie = Mavie::new();
    let at = "2026-12-25 12:00";
    let lacks = |mavie: &Mavie, at: &str, action| {
        let tapped = mavie.now("2026-12-25 12:00");
        mavie.screen(at).lacks(&action, &tapped)
    };
    assert!(lacks(&mavie, at, go_until("2026-12-29")));
    assert!(!lacks(&mavie, at, EndVacation));

    mavie.owner(at, go_until("2026-12-29"));
    assert!(!lacks(&mavie, at, go_until("2026-12-29")));
    assert!(lacks(&mavie, at, go_until("2026-12-30")));
    assert!(lacks(&mavie, at, EndVacation));
    // Also the day after, and until it is over.
    assert!(!lacks(&mavie, "2026-12-26 12:00", go_until("2026-12-29")));
    assert!(lacks(&mavie, "2026-12-26 12:00", EndVacation));
    assert!(!lacks(&mavie, "2026-12-29 12:00", go_until("2026-12-29")));

    // What it covers was saved all the same.
    for action in [pick(AfterWork), SetOff, Shrink, Later, answer(Skip)] {
        mavie.owner(at, action.clone());
        assert!(!lacks(&mavie, at, action.clone()), "{action:?}");
    }
    let meals = ate("2026-12-25", MealAnswer::Yes);
    mavie.owner(at, meals.clone());
    assert!(!lacks(&mavie, at, meals));
}
