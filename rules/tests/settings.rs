//! What the owner can set: every value has a default, holds from now on, and goes together with the
//! others, or Mavie says what would.

use crate::common;

use common::{Mavie, clock, move_to, weekday};
use mavie_rules::{
    Action::{AddBottle, CheckIn, Set},
    Clash::{self, *},
    Conflict,
    Event::AlarmFired,
    Habit::Movement,
    InBloom, MealAnswer,
    MealView::{self, Counts, CountsAndGoodNight, CountsByDay},
    Message, Screen,
    Setting::{self, *},
    Settings,
    Situation::{GetUp, Night, Planned},
    WaterTime::{Afternoon, Evening, Midday},
    Weekday::{self, Friday, Monday},
};

// 2026-12-24, a Thursday, is a free day by default. Then come three Movement Days.

/// The time of Fridays, or of another day.
fn friday(at: &str) -> Setting {
    weekday(Friday, Some(at))
}

fn water(which: mavie_rules::WaterTime, at: &str) -> Setting {
    let at = clock(at);
    Setting::WaterTime { which, at }
}

fn settings(mavie: &Mavie) -> Settings {
    mavie.screen("2026-12-24 09:00").settings
}

fn conflict_of(mavie: &Mavie, wanted: Setting) -> Option<Conflict> {
    let now = mavie.now("2026-12-24 09:00");
    mavie.screen_at(&now).conflict(wanted, &now)
}

/// Mavie after the owner set these, one after the other.
fn having_set(all: &[Setting]) -> Mavie {
    let mut mavie = Mavie::new();
    for setting in all {
        let conflict = conflict_of(&mavie, *setting);
        assert_eq!(conflict, None, "{setting:?}");
        mavie.owner("2026-12-24 09:00", Set(*setting));
        assert!(!lacks(&mavie, *setting), "{setting:?}");
    }
    mavie
}

fn lacks(mavie: &Mavie, setting: Setting) -> bool {
    let screen = mavie.screen("2026-12-24 09:00");
    screen.lacks(&Set(setting), &mavie.now("2026-12-24 09:00"))
}

/// Each push with its time, on a day that begins with these settings and that nobody touches.
fn pushes_on(day: &str, all: &[Setting]) -> Vec<(String, Message)> {
    let mut mavie = having_set(all);
    let start = mavie.event("2026-12-24 09:00", AlarmFired);
    let until = mavie.now(&format!("{day} 12:00")) + jiff::ToSpan::days(1);
    let until = until.strftime("%Y-%m-%d %H:%M").to_string();
    let sent = mavie.alarms_until(&until, start.next_wake).into_iter();
    let from = mavie.now(&format!("{day} 04:00"));
    let of_day = sent.filter(|(at, _)| {
        let at = mavie.now(at);
        from <= at && at < &from + jiff::ToSpan::days(1)
    });
    of_day
        .map(|(at, push)| (at[11..].to_owned(), push.message))
        .collect()
}

fn times_on(day: &str, all: &[Setting]) -> Vec<String> {
    pushes_on(day, all).into_iter().map(|(at, _)| at).collect()
}

/// Why that can't be set after `all`, and what works instead.
fn conflict_after(all: &[Setting], wanted: Setting) -> Option<(Clash, Option<Setting>)> {
    let mut mavie = having_set(all);
    let before = settings(&mavie);
    let conflict = conflict_of(&mavie, wanted)?;

    mavie.owner("2026-12-24 09:00", Set(wanted));
    assert_eq!(settings(&mavie), before, "it changes nothing");
    assert!(lacks(&mavie, wanted));
    if let Some(instead) = conflict.instead {
        assert_eq!(conflict_of(&mavie, instead), None);
    }
    Some((conflict.clash, conflict.instead))
}

fn conflict(wanted: Setting) -> Option<(Clash, Option<Setting>)> {
    conflict_after(&[], wanted)
}

#[test]
fn without_settings_everything_is_as_it_was() {
    let mavie = Mavie::new();
    let settings = settings(&mavie);

    assert_eq!(settings.movement_target(), 4);
    assert_eq!((settings.water_target, settings.bottle_ml), (2, 890));
    assert_eq!(settings.water_target_ml(), 1780);
    assert_eq!(
        times_on("2026-12-25", &[]),
        [
            "13:00", "17:00", "18:45", "18:55", "19:05", "19:15", "21:00", "22:00"
        ]
    );
}

#[test]
fn a_whole_day_follows_the_times_that_are_set() {
    let all = [
        SilentUntil(clock("09:00")),
        SilentFrom(clock("23:00")),
        friday("18:00"),
        FirstNudge(30),
        water(Midday, "12:00"),
        water(Afternoon, "15:00"),
        water(Evening, "19:30"),
        MealsAt(clock("21:15")),
    ];
    let sent = pushes_on("2026-12-25", &all);

    let expected = [
        ("12:00", Message::WaterMidday),
        ("15:00", Message::WaterAfternoon),
        ("17:30", Message::NudgeFirst),
        ("17:55", Message::NudgeBefore),
        ("18:05", Message::NudgeAfter),
        ("18:15", Message::NudgeLast),
        ("19:30", Message::WaterEvening),
        ("21:15", Message::Meals),
    ];
    let sent: Vec<_> = sent.iter().map(|(at, it)| (at.as_str(), *it)).collect();
    assert_eq!(sent, expected);
}

#[test]
fn a_day_can_go_on_after_midnight() {
    let all = [
        SilentFrom(clock("02:00")),
        MealsAt(clock("00:30")),
        water(Evening, "22:00"),
        friday("23:50"),
    ];
    let sent = times_on("2026-12-25", &all);

    let late = ["23:35", "23:45", "23:55", "00:05", "00:35"];
    assert_eq!(sent[sent.len() - 5..], late, "{sent:?}");

    let mavie = having_set(&all);
    assert_eq!(mavie.situation("2026-12-25 23:00"), Planned(clock("23:50")));
    assert_eq!(mavie.situation("2026-12-26 00:34"), GetUp);
    assert_eq!(mavie.situation("2026-12-26 00:35"), Night);
}

#[test]
fn no_push_is_worth_delivering_into_the_silent_hours() {
    let mut mavie = having_set(&[SilentFrom(clock("22:20"))]);

    let sent = mavie.event("2026-12-24 22:00", AlarmFired).pushes;

    assert_eq!(sent[0].message, Message::Meals);
    assert_eq!(sent[0].useful_for.as_secs(), 20 * 60);
}

#[test]
fn a_late_time_keeps_mavie_up_until_its_last_nudge_is_over() {
    let mut mavie = having_set(&[friday("21:00")]);
    let at = |mavie: &Mavie, time: &str| mavie.situation(&format!("2026-12-25 {time}"));

    assert_eq!(at(&mavie, "20:30"), Planned(clock("21:00")));
    assert_eq!(at(&mavie, "20:45"), GetUp);
    assert_eq!(at(&mavie, "21:44"), GetUp);
    assert_eq!(at(&mavie, "21:45"), Night);
    // An open app looks again by itself.
    let now = mavie.now("2026-12-25 21:01");
    let next = mavie.screen("2026-12-25 21:01").next_moment(&now);
    assert_eq!(next, mavie.now("2026-12-25 21:45").timestamp());

    // There is nothing to stay up for with another time.
    mavie.owner("2026-12-25 12:00", move_to("2026-12-25", "13:00"));
    assert_eq!(at(&mavie, "20:30"), Night);
    assert_eq!(mavie.situation("2026-12-24 20:30"), Night);
}

#[test]
fn the_target_is_the_number_of_weekdays_and_the_hill_has_as_many_places() {
    let only_friday =
        [Weekday::Tuesday, Weekday::Saturday, Weekday::Sunday].map(|it| weekday(it, None));
    let five = [weekday(Monday, Some("12:00"))];
    for (all, target, hill, words) in [
        (&only_friday[..], 1, "*", InBloom::Target(1)),
        (&only_friday[..2], 2, "*.", InBloom::Open(1)),
        (&five, 5, "*....", InBloom::Open(1)),
    ] {
        let mut mavie = having_set(all);
        assert_eq!(settings(&mavie).movement_target(), target);
        let words_before = mavie.screen("2026-12-24 12:00").in_bloom();
        assert_eq!(words_before, Some(InBloom::Room(target)));

        mavie.owner("2026-12-24 12:00", CheckIn(Movement));

        let screen = mavie.screen("2026-12-24 12:00");
        let shown: String = screen
            .flowers()
            .iter()
            .map(|blooms| if *blooms { '*' } else { '.' })
            .collect();
        assert_eq!((shown.as_str(), screen.in_bloom()), (hill, Some(words)));
    }
}

#[test]
fn being_behind_on_water_goes_by_the_target() {
    let had = |target: u8, bottles: u8| {
        let mut mavie = having_set(&[WaterTarget(target)]);
        let day = "2026-12-24".parse().unwrap();
        let makes = bottles;
        let added = mavie.owner("2026-12-24 09:00", AddBottle { day, makes });
        let sent = mavie.alarms_until("2026-12-24 21:30", added.next_wake);
        let sent = sent.into_iter().map(|(_, push)| push.message);
        sent.collect::<Vec<_>>()
    };
    let (midday, afternoon, evening) = (
        Message::WaterMidday,
        Message::WaterAfternoon,
        Message::WaterEvening,
    );

    assert_eq!(had(1, 0), [midday, afternoon, evening]);
    assert_eq!(had(1, 1), []);
    assert_eq!(had(3, 1), [evening]);
    assert_eq!(had(5, 1), [afternoon, evening]);
    assert_eq!(had(5, 2), [evening]);
    assert_eq!(had(6, 5), [evening]);
    assert_eq!(had(6, 6), []);
}

#[test]
fn the_bottle_shows_the_target_that_is_set() {
    let mut mavie = having_set(&[WaterTarget(3), BottleMl(500)]);
    let day = "2026-12-24".parse().unwrap();
    mavie.owner("2026-12-24 09:00", AddBottle { day, makes: 3 });

    let screen = mavie.screen("2026-12-24 09:00");
    assert_eq!(screen.bottles_target(), Some(3));
    assert_eq!(screen.settings.water_target_ml(), 1500);
}

fn meals_at(screen: &Screen, mavie: &Mavie, at: &str) -> Option<MealView> {
    screen.meals(&mavie.now(&format!("2026-12-24 {at}")))
}

#[test]
fn the_way_to_the_meal_question_opens_two_hours_before_an_early_push() {
    let early = [
        water(Midday, "11:00"),
        water(Afternoon, "13:00"),
        water(Evening, "15:00"),
        MealsAt(clock("16:30")),
    ];
    let mut mavie = having_set(&early);
    let screen = mavie.screen("2026-12-24 09:00");
    assert_eq!(meals_at(&screen, &mavie, "14:29"), None);
    assert_eq!(meals_at(&screen, &mavie, "14:30"), Some(MealView::Question));
    let now = mavie.now("2026-12-24 14:00");
    assert_eq!(
        screen.next_moment(&now),
        mavie.now("2026-12-24 14:30").timestamp()
    );

    mavie.owner(
        "2026-12-24 15:00",
        common::ate("2026-12-24", MealAnswer::Yes),
    );
    let screen = mavie.screen("2026-12-24 15:00");
    // Nobody wishes a good evening in the afternoon.
    for (at, view) in [
        ("15:00", CountsByDay),
        ("17:30", Counts),
        ("22:00", CountsAndGoodNight),
    ] {
        assert_eq!(meals_at(&screen, &mavie, at), Some(view));
    }

    let late = having_set(&[MealsAt(clock("23:00"))]);
    let screen = late.screen("2026-12-24 09:00");
    assert_eq!(meals_at(&screen, &late, "19:59"), None);
    assert!(meals_at(&screen, &late, "20:00").is_some());
}

#[test]
fn a_time_in_silence_comes_with_the_nearest_that_works() {
    // The first nudge comes a quarter of an hour before, and the silent hours end as long before
    // that.
    let later = [friday("11:30")];
    let eleven = Some(friday("11:00"));
    let wanted = |at| conflict_after(&later, friday(at));
    assert_eq!(wanted("10:00"), Some((StillSilent, eleven)));
    assert_eq!(wanted("10:40"), Some((CallsTooEarly, eleven)));
    assert_eq!(wanted("11:00"), None);
    // The one there is works best.
    let wanted = conflict_after(&[friday("11:00")], friday("10:00"));
    assert_eq!(wanted, Some((StillSilent, None)));

    // The last one comes a quarter of an hour after.
    let wanted = |at| conflict(friday(at));
    let twenty_to_midnight = Some(friday("23:40"));
    assert_eq!(wanted("23:50"), Some((CallsTooLate, twenty_to_midnight)));
    assert_eq!(wanted("00:30"), Some((SilentAgain, twenty_to_midnight)));
    assert_eq!(wanted("23:44"), None);

    let half_past_ten = Some(water(Midday, "10:30"));
    let wanted = conflict(water(Midday, "08:00"));
    assert_eq!(wanted, Some((StillSilent, half_past_ten)));
    let before_midnight = Some(MealsAt(clock("23:55")));
    let wanted = conflict(MealsAt(clock("00:00")));
    assert_eq!(wanted, Some((SilentAgain, before_midnight)));
}

#[test]
fn a_quarter_of_an_hour_is_between_the_silent_hours_and_the_first_nudge() {
    let later = [friday("11:10")];
    let eleven = Some(friday("11:00"));
    for at in ["10:45", "10:55"] {
        let wanted = conflict_after(&later, friday(at));
        assert_eq!(wanted, Some((CallsTooSoon, eleven)), "{at}");
    }

    let wanted = conflict_after(&later, FirstNudge(30));
    assert_eq!(wanted, Some((CallsTooSoon, Some(FirstNudge(20)))));

    let until = |at| conflict_after(&later, SilentUntil(clock(at)));
    let twenty_to_eleven = Some(SilentUntil(clock("10:40")));
    assert_eq!(until("10:45"), Some((Silences, twenty_to_eleven)));
    assert_eq!(until("10:40"), None);
}

#[test]
fn an_earlier_first_nudge_must_not_come_in_silence() {
    let early = [FirstNudge(10), friday("10:55")];
    let wanted = conflict_after(&early, FirstNudge(30));
    assert_eq!(wanted, Some((CallsTooEarly, None)));
}

#[test]
fn the_meal_question_never_waits_for_a_nudge_until_the_silent_hours() {
    let silent_from = |at| SilentFrom(clock(at));
    // The last nudge comes at 22:00, and the question half an hour later.
    let late_time = friday("21:45");

    let wanted = conflict_after(&[silent_from("22:30")], late_time);
    // At 21:40 it can still come at 22:25.
    let earlier = Some(friday("21:40"));
    assert_eq!(wanted, Some((HoldsUpMeals, earlier)));

    let wanted = conflict_after(&[late_time], silent_from("22:30"));
    let later = Some(silent_from("22:35"));
    assert_eq!(wanted, Some((Silences, later)));

    let before_it = [
        water(Evening, "20:00"),
        MealsAt(clock("21:00")),
        late_time,
        silent_from("22:30"),
    ];
    let wanted = conflict_after(&before_it, MealsAt(clock("22:00")));
    assert_eq!(wanted, Some((HoldsUpMeals, None)));
}

#[test]
fn water_stays_in_order_and_an_hour_before_the_meal_question() {
    assert_eq!(
        conflict(water(Afternoon, "13:00")),
        Some((WaterOutOfOrder, Some(water(Afternoon, "13:05"))))
    );
    assert_eq!(
        conflict(water(Evening, "21:30")),
        Some((MealsTooSoon, None))
    );
    let last_one = [water(Evening, "20:00")];
    assert_eq!(
        conflict_after(&last_one, MealsAt(clock("20:10"))),
        Some((MealsTooSoon, Some(MealsAt(clock("21:00")))))
    );
}

#[test]
fn the_silent_hours_leave_out_no_time_that_today_kept() {
    // Nothing else of the week is as late.
    let mut mavie = Mavie::new();
    let at = "2026-12-25 12:00";
    for earlier in [Weekday::Saturday, Weekday::Sunday, Weekday::Tuesday] {
        mavie.owner(at, Set(weekday(earlier, Some("15:00"))));
    }
    for setting in [
        water(Afternoon, "14:00"),
        water(Evening, "15:00"),
        MealsAt(clock("17:00")),
        friday("11:30"),
    ] {
        mavie.owner(at, Set(setting));
    }
    let screen = mavie.screen(at);
    assert_eq!(screen.time(), Some(clock("19:00")));
    let conflict = screen.conflict(SilentFrom(clock("18:00")), &mavie.now(at));
    let conflict = conflict.map(|it| (it.clash, it.instead));
    assert_eq!(conflict, Some((Silences, Some(SilentFrom(clock("19:05"))))));
}

#[test]
fn a_time_for_today_blocks_no_setting_where_it_is_still_the_day_before() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Pacific/Auckland");
    // Too soon after the silent hours for any day but today.
    mavie.owner("2026-12-25 09:00", move_to("2026-12-25", "10:35"));
    mavie.travel_to("America/Los_Angeles");
    let at = "2026-12-24 12:00";
    let screen = mavie.screen(at);
    assert_eq!(screen.coming_days()[0].time, Some(clock("10:35")));
    assert_eq!(screen.conflict(FirstNudge(10), &mavie.now(at)), None);
}

#[test]
fn the_silent_hours_cover_the_night_and_nothing_that_mavie_says() {
    let until = |at| conflict(SilentUntil(clock(at)));
    let five = Some(SilentUntil(clock("05:00")));
    assert_eq!(until("03:00"), Some((LeavesOutNight, five)));
    assert_eq!(until("05:00"), None);

    let from = |at| conflict(SilentFrom(clock(at)));
    // The Meal Question comes at 22:00.
    let after_it = Some(SilentFrom(clock("22:05")));
    assert_eq!(from("21:00"), Some((Silences, after_it)));
    let four = Some(SilentFrom(clock("04:00")));
    assert_eq!(from("05:00"), Some((LeavesOutNight, four)));
    assert_eq!(from("04:00"), None);
}

#[test]
fn numbers_have_limits() {
    for (wanted, nearest) in [
        (WaterTarget(9), WaterTarget(6)),
        (BottleMl(20), BottleMl(100)),
        (BottleMl(9000), BottleMl(3000)),
        (FirstNudge(5), FirstNudge(10)),
    ] {
        assert_eq!(conflict(wanted), Some((OutOfRange, Some(nearest))));
    }
}

#[test]
fn a_setting_that_is_not_stored_yet_takes_no_other_away() {
    let some = r#"{"settings":{"water_target":4,"silence":{"from":"23:00:00"}}}"#;
    let screen = Mavie::stored(some).screen("2026-12-24 09:00");
    assert_eq!(screen.settings.water_target, 4);
    assert_eq!(screen.settings.silence.until, clock("10:30"));
}
