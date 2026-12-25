//! What the owner can set: every value has a default, holds from now on, and goes together with the
//! others, or Mavie says what would.

mod common;

use common::{Mavie, SAO_PAULO, clock, move_slot, pick, set_day};
use mavie_rules::{
    Action::{self, AddBottle, CheckIn, Set, UndoCheckIn},
    Clash::{self, *},
    DayKind::{self, Home, Office},
    Event::AlarmFired,
    Habit::Movement,
    InBloom, MealAnswer,
    MealView::{self, Counts, CountsAndGoodNight, CountsByDay},
    Message,
    MovementSlot::{AfterWork, BeforeWork, Lunch},
    Screen,
    Setting::{self, *},
    Settings,
    Situation::{self, GetUp, Night, OfficeDay, Planned, Question},
    WaterTime::{Afternoon, Evening, Midday},
    Weekday::{self, Friday, Monday, Thursday, Wednesday},
};

// 2026-12-24 is a Thursday, an Office Day by default. Then come three Home Days.

fn slot(slot: mavie_rules::MovementSlot, at: &str) -> Setting {
    let at = clock(at);
    SlotTime { slot, at }
}

fn water(which: mavie_rules::WaterTime, at: &str) -> Setting {
    let at = clock(at);
    Setting::WaterTime { which, at }
}

fn weekday(weekday: Weekday, kind: DayKind) -> Setting {
    Setting::Weekday { weekday, kind }
}

fn settings(mavie: &Mavie) -> Settings {
    mavie.screen("2026-12-24 09:00").settings
}

/// Mavie after the owner set these, one after the other.
fn having_set(all: &[Setting]) -> Mavie {
    let mut mavie = Mavie::new();
    for setting in all {
        let conflict = settings(&mavie).conflict(*setting);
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
    let conflict = before.conflict(wanted)?;

    mavie.owner("2026-12-24 09:00", Set(wanted));
    assert_eq!(settings(&mavie), before, "it changes nothing");
    assert!(lacks(&mavie, wanted));
    if let Some(instead) = conflict.instead {
        assert_eq!(before.conflict(instead), None);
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

    assert_eq!(settings.movement_target(), 3);
    assert_eq!((settings.water_target, settings.bottle_ml), (2, 890));
    assert_eq!(settings.water_target_ml(), 1780);
    assert_eq!(
        times_on("2026-12-25", &[]),
        [
            "10:30", "13:00", "17:00", "18:45", "18:55", "19:05", "19:15", "21:00", "22:00"
        ]
    );
}

#[test]
fn a_whole_day_follows_the_times_that_are_set() {
    let all = [
        SilentUntil(clock("09:00")),
        SilentFrom(clock("23:00")),
        slot(AfterWork, "18:00"),
        FirstNudge(30),
        water(Midday, "12:00"),
        water(Afternoon, "15:00"),
        water(Evening, "19:30"),
        MealsAt(clock("21:15")),
    ];
    let sent = pushes_on("2026-12-25", &all);

    let expected = [
        ("09:00", Message::Question),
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
        slot(AfterWork, "23:50"),
    ];
    let sent = times_on("2026-12-25", &all);

    let late = ["23:35", "23:45", "23:55", "00:05", "00:35"];
    assert_eq!(sent[sent.len() - 5..], late, "{sent:?}");

    let mut mavie = having_set(&all);
    mavie.owner("2026-12-25 09:00", pick(AfterWork));
    assert_eq!(mavie.situation("2026-12-25 23:00"), Planned(AfterWork));
    assert_eq!(mavie.situation("2026-12-26 00:34"), GetUp(AfterWork));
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
fn a_late_slot_keeps_mavie_up_until_its_last_nudge_is_over() {
    let mut mavie = having_set(&[slot(AfterWork, "21:00")]);
    let at = |mavie: &Mavie, time: &str| mavie.situation(&format!("2026-12-25 {time}"));

    assert_eq!(at(&mavie, "20:30"), Question);
    assert_eq!(at(&mavie, "20:45"), GetUp(AfterWork));
    assert_eq!(at(&mavie, "21:44"), GetUp(AfterWork));
    assert_eq!(at(&mavie, "21:45"), Night);
    // An open app looks again by itself.
    let now = mavie.now("2026-12-25 21:01");
    let next = mavie.screen("2026-12-25 21:01").next_moment(&now);
    assert_eq!(next, mavie.now("2026-12-25 21:45").timestamp());

    // There is nothing to stay up for with another slot, or once it was skipped.
    mavie.owner("2026-12-25 12:00", pick(Lunch));
    assert_eq!(at(&mavie, "20:30"), Night);
    assert_eq!(mavie.situation("2026-12-24 20:30"), Night);
}

#[test]
fn changing_the_weekdays_leaves_the_past_and_flipped_days_alone() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-14 09:00", AlarmFired);
    // Monday the 28th.
    mavie.owner("2026-12-24 09:00", set_day("2026-12-28", Home));
    mavie.owner("2026-12-24 09:00", Set(weekday(Wednesday, Home)));
    mavie.owner("2026-12-24 09:01", Set(weekday(Monday, Office)));
    mavie.owner("2026-12-24 09:01", Set(weekday(Friday, Office)));

    let screen = mavie.screen("2026-12-24 09:02");
    let kinds: Vec<_> = screen.days.iter().map(|it| it.kind).collect();
    assert_eq!(kinds, [Office, Office, Home, Home, Home, Home, Home]);
    assert_eq!(screen.settings.home_weekdays.kind(Friday), Office);
}

/// Whether that Monday, a Home Day by the owner's word, follows a Lapse.
fn is_comeback(mavie: &Mavie) -> bool {
    mavie.situation("2026-12-28 09:00") == Situation::Comeback
}

#[test]
fn changing_the_weekdays_brings_no_comeback_and_hides_none() {
    // Tuesday to Thursday: one Home Day went by without a check-in.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", set_day("2026-12-28", Home));
    let mut unchanged = mavie.clone();
    for it in [Wednesday, Thursday] {
        mavie.owner("2026-12-25 09:00", Set(weekday(it, Home)));
    }
    mavie.owner("2026-12-25 12:00", CheckIn(Movement));
    unchanged.owner("2026-12-25 12:00", CheckIn(Movement));
    // Two Home Days since the check-in, with either.
    assert!(!is_comeback(&mavie) && !is_comeback(&unchanged));

    // If Wednesday and Thursday had become Home Days in the past too, Friday would be in a Lapse.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-22 09:00", pick(Lunch));
    for it in [Wednesday, Thursday] {
        mavie.owner("2026-12-25 04:30", Set(weekday(it, Home)));
    }
    assert_eq!(mavie.situation("2026-12-25 09:00"), Question);

    // Three Home Days went by, and stay what they were.
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", set_day("2026-12-28", Home));
    for it in [Friday, Weekday::Saturday, Weekday::Sunday] {
        mavie.owner("2026-12-28 05:00", Set(weekday(it, Office)));
    }
    assert!(is_comeback(&mavie));
}

#[test]
fn making_today_a_home_day_is_like_flipping_it() {
    let mut set = Mavie::new();
    set.event("2026-12-24 09:00", AlarmFired);
    let mut flipped = set.clone();
    assert_eq!(set.situation("2026-12-24 12:59"), OfficeDay);

    set.owner("2026-12-24 13:01", Set(weekday(Thursday, Home)));
    flipped.owner("2026-12-24 13:01", set_day("2026-12-24", Home));

    let shown = |mavie: &Mavie| mavie.screen("2026-12-24 13:02").unanswered_slot;
    assert_eq!(shown(&set), Some(AfterWork));
    assert_eq!(shown(&set), shown(&flipped));
    assert_eq!(set.situation("2026-12-24 13:02"), Question);
}

#[test]
fn weekdays_changed_twice_across_a_date_line_keep_the_oldest_past() {
    let mut mavie = Mavie::new();
    mavie.travel_to("Pacific/Auckland");
    // Still the 23rd in São Paulo.
    mavie.owner("2026-12-24 09:00", Set(weekday(Monday, Home)));
    mavie.travel_to(SAO_PAULO);
    mavie.owner("2026-12-23 18:00", Set(weekday(Wednesday, Home)));

    let screen = mavie.screen("2026-12-23 18:00");
    let kinds: Vec<_> = screen.days.iter().map(|it| it.kind).collect();
    assert_eq!(kinds, [Home, Office, Home, Home, Home, Home, Home]);
}

#[test]
fn without_any_home_day_mavie_still_writes_once_a_week_in_an_absence() {
    let mut mavie = Mavie::new();
    for it in Weekday::ALL {
        mavie.owner("2026-12-24 09:00", Set(weekday(it, Office)));
    }
    let last = mavie.owner("2026-12-24 09:00", CheckIn(Movement));

    let sent = mavie.alarms_until("2027-01-20 23:59", last.next_wake);

    let weekly: Vec<_> = sent
        .iter()
        .filter(|(_, push)| push.message == Message::Weekly)
        .map(|(at, _)| at.as_str())
        .collect();
    assert_eq!(weekly, ["2027-01-07 10:30", "2027-01-14 10:30"]);
}

#[test]
fn the_hill_has_as_many_places_as_the_target() {
    for (target, hill, words) in [
        (1, "*", InBloom::Target(1)),
        (2, "*.", InBloom::Open(1)),
        (5, "*....", InBloom::Open(1)),
    ] {
        let mut mavie = having_set(&[MovementTarget(target)]);
        let words_before = mavie.screen("2026-12-24 12:00").in_bloom();
        assert_eq!(words_before, InBloom::None(target));

        mavie.owner("2026-12-24 12:00", CheckIn(Movement));

        let screen = mavie.screen("2026-12-24 12:00");
        let shown: String = screen
            .flowers()
            .iter()
            .map(|blooms| if *blooms { '*' } else { '.' })
            .collect();
        assert_eq!((shown.as_str(), screen.in_bloom()), (hill, words));
    }
}

#[test]
fn another_target_counts_from_this_week_on_and_celebrates_nothing_again() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 12:00", CheckIn(Movement));
    mavie.owner("2026-12-24 12:01", UndoCheckIn(Movement));
    mavie.owner("2026-12-24 12:02", CheckIn(Movement));

    let set = Set(MovementTarget(1));
    let screen = mavie.owner("2026-12-24 12:02", set.clone());
    assert!(screen.pushes.is_empty());

    let screen = mavie.screen("2026-12-24 12:02");
    let now = mavie.now("2026-12-24 12:02");
    assert_eq!(screen.opened_today(), Some(InBloom::Target(1)));
    assert_eq!(screen.celebration(&set, &now, &now), None);
    assert_eq!(screen.bottle_response(&set), None);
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
    // The first nudge comes a quarter of an hour before, and the question as long before that.
    let later = [slot(BeforeWork, "11:30")];
    let eleven = Some(slot(BeforeWork, "11:00"));
    let wanted = |at| conflict_after(&later, slot(BeforeWork, at));
    assert_eq!(wanted("10:00"), Some((StillSilent, eleven)));
    assert_eq!(wanted("10:40"), Some((CallsTooEarly, eleven)));
    assert_eq!(wanted("11:00"), None);
    // The one there is works best.
    let wanted = conflict(slot(BeforeWork, "10:00"));
    assert_eq!(wanted, Some((StillSilent, None)));

    // The last one comes a quarter of an hour after.
    let wanted = |at| conflict(slot(AfterWork, at));
    let twenty_to_midnight = Some(slot(AfterWork, "23:40"));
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
fn the_question_always_has_a_quarter_of_an_hour_before_the_first_nudge() {
    let later = [slot(BeforeWork, "11:10")];
    let eleven = Some(slot(BeforeWork, "11:00"));
    for at in ["10:45", "10:55"] {
        let wanted = conflict_after(&later, slot(BeforeWork, at));
        assert_eq!(wanted, Some((AsksFirst, eleven)), "{at}");
    }

    let wanted = conflict_after(&later, FirstNudge(30));
    assert_eq!(wanted, Some((AsksFirst, Some(FirstNudge(20)))));
    // The one there is works best.
    assert_eq!(conflict(FirstNudge(20)), Some((AsksFirst, None)));

    let until = |at| conflict_after(&later, SilentUntil(clock(at)));
    let twenty_to_eleven = Some(SilentUntil(clock("10:40")));
    assert_eq!(until("10:45"), Some((Silences, twenty_to_eleven)));
    assert_eq!(until("10:40"), None);
}

#[test]
fn an_earlier_first_nudge_must_not_come_in_silence() {
    let early = [FirstNudge(10), slot(BeforeWork, "10:55")];
    let wanted = conflict_after(&early, FirstNudge(30));
    assert_eq!(wanted, Some((CallsTooEarly, None)));
}

#[test]
fn the_meal_question_never_waits_for_a_slot_until_the_silent_hours() {
    let silent_from = |at| SilentFrom(clock(at));
    // The last nudge comes at 22:00, and the question half an hour later.
    let late_slot = slot(AfterWork, "21:45");

    let wanted = conflict_after(&[silent_from("22:30")], late_slot);
    // At 21:40 it can still come at 22:25.
    let earlier = Some(slot(AfterWork, "21:40"));
    assert_eq!(wanted, Some((HoldsUpMeals, earlier)));

    let wanted = conflict_after(&[late_slot], silent_from("22:30"));
    let later = Some(silent_from("22:35"));
    assert_eq!(wanted, Some((Silences, later)));

    let before_the_slot = [
        water(Evening, "20:00"),
        MealsAt(clock("21:00")),
        late_slot,
        silent_from("22:30"),
    ];
    let wanted = conflict_after(&before_the_slot, MealsAt(clock("22:00")));
    assert_eq!(wanted, Some((HoldsUpMeals, None)));
}

#[test]
fn slots_stay_an_hour_apart_and_in_order() {
    let noon = Some(slot(Lunch, "12:00"));
    assert_eq!(conflict(slot(Lunch, "11:59")), Some((SlotsTooClose, noon)));
    assert_eq!(conflict(slot(Lunch, "12:00")), None);
    let six = Some(slot(Lunch, "18:00"));
    assert_eq!(conflict(slot(Lunch, "20:00")), Some((SlotsTooClose, six)));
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
fn the_silent_hours_cover_the_night_and_nothing_that_mavie_says() {
    let until = |at| conflict(SilentUntil(clock(at)));
    // The question comes at 10:30, and the first nudge before work at 10:45.
    assert_eq!(until("11:30"), Some((Silences, None)));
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
        (MovementTarget(0), MovementTarget(1)),
        (MovementTarget(8), MovementTarget(7)),
        (WaterTarget(9), WaterTarget(6)),
        (BottleMl(20), BottleMl(100)),
        (BottleMl(9000), BottleMl(3000)),
        (FirstNudge(5), FirstNudge(10)),
    ] {
        assert_eq!(conflict(wanted), Some((OutOfRange, Some(nearest))));
    }
}

#[test]
fn an_older_app_and_an_older_state_do_without_settings() {
    let mavie = having_set(&[MovementTarget(2)]);
    let screen = serde_json::to_value(mavie.screen("2026-12-24 09:00")).unwrap();
    let mut older = screen.clone();
    older.as_object_mut().unwrap().remove("settings");
    let older: Screen = serde_json::from_value(older).unwrap();
    assert_eq!(older.settings, Settings::default());

    // One that a later version adds must not take the others away.
    let some = r#"{"settings":{"water_target":4,"silence":{"from":"23:00:00"}}}"#;
    let screen = Mavie::stored(some).screen("2026-12-24 09:00");
    assert_eq!(screen.settings.water_target, 4);
    assert_eq!(screen.settings.silence.until, clock("10:30"));
}

#[test]
fn actions_keep_their_names() {
    for (action, json) in [
        (
            move_slot(BeforeWork, "09:30"),
            r#"{"set":{"slot_time":{"slot":"before_work","at":"09:30:00"}}}"#,
        ),
        (
            Set(weekday(Monday, Home)),
            r#"{"set":{"weekday":{"weekday":"monday","kind":"home"}}}"#,
        ),
        (Set(MovementTarget(2)), r#"{"set":{"movement_target":2}}"#),
    ] {
        assert_eq!(serde_json::to_string(&action).unwrap(), json);
        assert_eq!(serde_json::from_str::<Action>(json).unwrap(), action);
    }
}
