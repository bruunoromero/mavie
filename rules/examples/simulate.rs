//! Lets made-up owners live with Mavie for weeks and checks what must hold on every day,
//! however events, alarms, Laters and travel fall together. What a push says and when is up
//! to the tests; this finds the combinations that nobody thought of.
//!
//! `npm run simulate` runs it, and can compare with an older version (`scripts/simulate.sh`).
//! So it must also build with older rules: name actions and messages only by their JSON, and use
//! no part of the rules that an older version lacks.

use jiff::{
    SignedDuration, Timestamp, ToSpan, Zoned,
    civil::{Date, Time, time},
    tz::TimeZone,
};
use mavie_rules::{
    Action, Event, Outcome, Push, Screen, State, SubscriptionFingerprint, day_of, handle, screen,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    process::ExitCode,
    thread,
};

const ZONES: [&str; 5] = [
    "America/Sao_Paulo",
    "America/New_York",
    "Asia/Tokyo",
    "Europe/Lisbon",
    "Pacific/Auckland",
];
/// Half of what owners do is close to these, because pushes, slots and Laters meet there.
const BUSY_TIMES: [(i8, i8); 16] = [
    (10, 31),
    (12, 30),
    (12, 55),
    (13, 3),
    (16, 45),
    (17, 2),
    (18, 40),
    (19, 10),
    (20, 35),
    (20, 58),
    (21, 10),
    (21, 35),
    (21, 55),
    (22, 5),
    (22, 40),
    (23, 20),
];
const WATER: [&str; 3] = ["water_midday", "water_afternoon", "water_evening"];
const MORNING: [&str; 3] = ["question", "comeback", "weekly"];
const HALF_AN_HOUR: SignedDuration = SignedDuration::from_mins(30);
const ABSENT_AFTER_DAYS: i32 = 14;
/// How many Home Days at least go by before a Comeback.
const LAPSE_DAYS: i32 = 3;
/// How many alarms in a row may fire at the same moment. More would never end.
const MOST_AT_ONCE: usize = 5;
/// The words of all pushes.
const LOCALE: &str = include_str!("../../frontend/locales/pt-BR.json");
/// Where a Routine can be done.
const PLACES: [&str; 3] = ["gym", "home", "outside"];
/// What in the words of a push names a place or what is done there, and what the Routine that the
/// push is about must be then.
const NAMES_A_PLACE: [(&str, Fits); 12] = [
    ("academia", |it| it["place"] == "gym"),
    ("aparelho", |it| it["place"] == "gym"),
    ("esteira", |it| is_only(it, "treadmill")),
    ("episódio", |it| is_only(it, "treadmill")),
    ("em casa", |it| it["place"] == "home"),
    ("nem precisa sair", |it| it["place"] == "home"),
    ("aqui mesmo", |it| it["place"] == "home"),
    ("na rua", is_walk),
    ("lá fora", is_walk),
    ("quarteirão", is_walk),
    ("sair e andar", is_walk),
    ("a porta e andar", is_walk),
];
type Fits = fn(&Value) -> bool;
/// The settings that are times, which owners can put back.
const TIMES: [&str; 6] = [
    "slot_time",
    "first_nudge",
    "water_time",
    "meals_at",
    "silent_from",
    "silent_until",
];
const REVIEWED_WEEKS: usize = 4;
const MOST_DAYS_PROPOSING: usize = 3;
/// After how many alarms it is tried out what setting a time would do then, and how many times.
const TRIES_PERCENT: u64 = 2;
const TRIES: usize = 4;
/// How many examples of each problem are shown.
const EXAMPLES: usize = 2;
/// How much of what happened before a problem is shown.
const HISTORY: usize = 16;

/// The Routine that a push is about on a screen: the tiny one that a Comeback
/// suggests, or the next.
fn about<'a>(message: &str, screen: &'a Value) -> Option<&'a Value> {
    let is_comeback = message.contains("comeback");
    let id = &screen[if is_comeback {
        "tiny_routine"
    } else {
        "next_routine"
    }];
    screen["routines"]
        .as_array()?
        .iter()
        .find(|it| it["id"] == *id)
}

fn is_only(routine: &Value, exercise: &str) -> bool {
    let mut all = routine["exercises"].as_array().unwrap().iter();
    all.all(|it| it["exercise"] == exercise)
}

/// What the words of a Comeback that say ten minutes need.
fn is_ten_minutes(routine: &Value) -> bool {
    let all = routine["exercises"].as_array().unwrap();
    all.len() == 1 && all[0]["amount"] == json!({ "minutes": 10 })
}

fn is_walk(routine: &Value) -> bool {
    routine["place"] == "outside" && is_only(routine, "walk")
}

/// The same numbers for the same seed, on every computer.
struct Dice(u64);

impl Dice {
    fn new(seed: u64) -> Self {
        let mut dice = Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..5 {
            dice.below(2);
        }
        dice
    }

    fn below(&mut self, end: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) % end
    }

    fn percent(&mut self, chance: u64) -> bool {
        self.below(100) < chance
    }

    fn one_of<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.below(all.len() as u64) as usize]
    }

    fn minutes(&mut self, end: u64) -> SignedDuration {
        SignedDuration::from_mins(self.below(end) as i64)
    }
}

/// How well alarms keep their time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Alarms {
    OnTime,
    /// Up to this many minutes late, and sometimes twice.
    Late(u64),
}

#[derive(Clone, Debug)]
enum Doing {
    /// An [`Action`] as JSON.
    Action(Value),
    Opened,
    Phone(u64),
    PhoneGone(u64),
    /// A target of so many days a week, if two wait for an answer. Otherwise it is only a use of
    /// the app.
    AnswerTwoDays(u64),
    /// The last time that the owner set, as it was before.
    SetBack,
    /// Chooses a place for a Routine, both by this number.
    Move(u64),
    /// Says that the next set of a Workout is done, if one runs that has any left.
    Track,
    /// Takes back the last thing that made the day count.
    Undo,
}

struct Step {
    at: Zoned,
    doing: Doing,
}

/// A life that doesn't depend on what Mavie does, so that two versions can be given the same.
struct Owner {
    seed: u64,
    alarms: Alarms,
    steps: Vec<Step>,
    /// Whether they ever change a setting. Then an older version may do something else.
    sets: bool,
    /// Whether they ever go on Vacation, which an older version doesn't know.
    goes_away: bool,
    /// Whether they ever say that they aren't feeling well, which only the version before
    /// Milestone 12 knows. It then sent nothing about water and meals either.
    was_unwell: bool,
    /// Whether they ever say that they are on their way, or that it is to be something smaller,
    /// which only the version before Milestone 13 knows. It then called later, in other words, and
    /// after the first sent nothing about water.
    sets_off: bool,
    /// Whether they ever start a Workout, which an older version takes as a use of the app.
    trains: bool,
    /// The step before which a newer version takes over from the one it is compared with.
    updates_before: usize,
}

impl Owner {
    fn new(seed: u64) -> Self {
        let mut dice = Dice::new(seed);
        let alarms = [Alarms::OnTime, Alarms::Late(40), Alarms::Late(180)];
        // Only those with alarms on time can be compared.
        let alarms = alarms[[0, 0, 1, 2][dice.below(4) as usize]];
        let travels = dice.percent(30);
        let sets = dice.percent(40);
        let goes_away = dice.percent(30);
        // They have a phone, use the app all the same, and hardly ever say a word about Movement.
        let ignores = dice.percent(30);
        let sets_off = dice.percent(50);
        // Drawn apart, so that whoever starts no Workout lives as they did before there were any.
        let trains = Dice::new(!seed).percent(50);
        // Some stay for months, for what needs that. They do less, or few of their weeks would
        // count for the Target Review.
        let stays = dice.percent(20);
        let a_day = if stays {
            [3, 6][dice.below(2) as usize]
        } else {
            [3, 8, 20][dice.below(3) as usize]
        };
        // Some of them first go on Vacation after that, when a Proposal can be due.
        let goes_away_after = if stays && dice.percent(70) { 5 * 7 } else { 0 };
        let mut zone = zone(ZONES[0]);
        let first = Date::constant(2026, 1 + dice.below(12) as i8, 1 + dice.below(28) as i8);
        let mut now = at(first, time(8, 0, 0, 0), &zone);
        let days = if stays {
            60 + dice.below(60)
        } else {
            20 + dice.below(25)
        };
        let end = now.timestamp() + SignedDuration::from_hours(24 * days as i64);
        let mut steps = Vec::new();
        if dice.percent(60) {
            steps.extend(make_routines(&mut dice).map(|doing| Step {
                at: now.clone(),
                doing,
            }));
        }
        let begins_after = steps.len();
        // The last Workout they started, and its day.
        let mut last_workout = (0, day_of(&now));
        while now.timestamp() < end {
            let doing = if ignores && steps.len() == begins_after {
                Doing::Phone(0)
            } else if sets && dice.percent(2) {
                Doing::Move(dice.below(1000))
            } else if sets && dice.percent(13) {
                Doing::Action(json!({ "set": setting(&mut dice) }))
            } else if goes_away && day_of(&now) >= first + goes_away_after.days() && dice.percent(6)
            {
                Doing::Action(vacation(&mut dice, day_of(&now)))
            } else if ignores && dice.percent(95) {
                Doing::draw_without_movement(&mut dice, day_of(&now))
            } else if trains && dice.percent(15) {
                let (id, day) = last_workout;
                match dice.below(10) {
                    0..=4 => {
                        last_workout = (steps.len(), day_of(&now));
                        Doing::Action(start_workout(last_workout.0))
                    }
                    // Long after it began, or for the second time.
                    5..=7 => end_workout(&mut dice, id, day),
                    8 => Doing::Undo,
                    _ => Doing::Opened,
                }
            } else if stays && dice.percent(15) {
                Doing::AnswerTwoDays(2 + dice.below(2))
            } else {
                match Doing::draw(&mut dice, day_of(&now), steps.len() as u64) {
                    // Before Milestone 12, that left out the week too.
                    Doing::Action(it) if stays && it == UNWELL && dice.percent(80) => Doing::Opened,
                    Doing::Action(it) if !sets_off && (it == SET_OFF || it == SHRINK) => {
                        Doing::Opened
                    }
                    doing => doing,
                }
            };
            let sets_time = doing.sets_time();
            let goes_late = goes_away_after > 0
                && matches!(&doing, Doing::Action(it) if it.get("go_on_vacation").is_some());
            let starts = matches!(&doing, Doing::Action(it) if it.get("start_workout").is_some());
            steps.push(Step {
                at: now.clone(),
                doing,
            });
            if sets_time && dice.percent(30) {
                let later = SignedDuration::from_secs(1 + dice.below(15 * 60) as i64);
                now = &now + later;
                steps.push(Step {
                    at: now.clone(),
                    doing: Doing::SetBack,
                });
            }
            // One with a Routine is even.
            if starts && last_workout.0.is_multiple_of(2) {
                for _ in 0..dice.below(6) {
                    now = &now + dice.minutes(60);
                    steps.push(Step {
                        at: now.clone(),
                        doing: Doing::Track,
                    });
                }
            }
            if starts && dice.percent(50) {
                now = &now + dice.minutes(200);
                let (id, day) = last_workout;
                steps.push(Step {
                    at: now.clone(),
                    doing: end_workout(&mut dice, id, day),
                });
            }
            // A check-in hides the Vacation, and then only the rules keep a Proposal back.
            if goes_late {
                now = &now + dice.minutes(5 * 60);
                steps.push(Step {
                    at: now.clone(),
                    doing: Doing::Action(json!({ "check_in": "movement" })),
                });
            }
            let next = next_time(&mut dice, &now, a_day);
            if travels && dice.percent(3) {
                zone = TimeZone::get(dice.one_of(&ZONES)).unwrap();
            }
            now = next.to_zoned(zone.clone());
        }
        let updates_before = if dice.percent(50) {
            dice.below(steps.len() as u64) as usize
        } else {
            0
        };
        let ever = |action: &str| {
            let is_it = |step: &Step| matches!(&step.doing, Doing::Action(it) if it == action);
            steps.iter().any(is_it)
        };
        Self {
            seed,
            alarms,
            was_unwell: ever(UNWELL),
            sets_off: ever(SET_OFF) || ever(SHRINK),
            trains,
            steps,
            sets,
            goes_away,
            updates_before,
        }
    }

    /// When the alarm for `wake` fires, and whether it does so twice. The same for the same time,
    /// whatever fired before.
    fn alarm(&self, wake: Timestamp) -> (Timestamp, bool) {
        let Alarms::Late(at_most) = self.alarms else {
            return (wake, false);
        };
        let mut dice = Dice::new(self.seed ^ wake.as_second() as u64);
        let late = if dice.percent(60) {
            SignedDuration::ZERO
        } else {
            dice.minutes(at_most)
        };
        (wake + late, dice.percent(20))
    }
}

/// Starts one with that id, and with a Routine if that is even.
fn start_workout(id: usize) -> Value {
    let exercises = json!([
        { "exercise": "leg_press", "amount": { "repetitions": { "sets": 2, "repetitions": 10 } } },
        { "exercise": "plank", "amount": { "seconds": { "sets": 1, "seconds": 30 } } },
        { "exercise": { "own": "Remada" }, "amount": { "minutes": 10 } },
    ]);
    let place = PLACES[id / 2 % 3];
    let routine = json!({ "id": id % 6, "name": "Ficha", "exercises": exercises, "place": place });
    let routine = id.is_multiple_of(2).then_some(routine);
    json!({ "start_workout": { "id": id, "routine": routine } })
}

/// The Workout that `screen` shows, with its next set done `now`, if one is left.
fn with_set(screen: &Value, now: &Zoned) -> Option<Value> {
    let mut workout = screen.get("workout")?.clone();
    let mut exercises = workout.get_mut("exercises")?.as_array_mut()?.iter_mut();
    let (exercise, set) = exercises.find_map(|it| {
        let set = it["sets"].as_array()?.iter().position(Value::is_null)?;
        Some((it, set))
    })?;
    exercise["sets"][set] = json!({ "count": 7 });
    // An older version doesn't know when, nor does one that began with it.
    if let Some(changed) = exercise.get_mut("changed").and_then(Value::as_array_mut) {
        changed.resize(changed.len().max(set + 1), 0.into());
        changed[set] = now.timestamp().as_millisecond().into();
    }
    Some(workout)
}

/// The last thing that made the day of `screen` count.
fn last_counted(screen: &Value) -> Option<&Value> {
    screen.get("counted")?.as_array()?.last()
}

/// Finishes or discards it.
fn end_workout(dice: &mut Dice, id: usize, day: Date) -> Doing {
    Doing::Action(if dice.percent(70) {
        json!({ "finish_workout": { "id": id, "day": day.to_string() } })
    } else {
        json!({ "discard_workout": { "id": id, "last_change": Timestamp::UNIX_EPOCH } })
    })
}

/// Goes on one, changes its day back or ends it, whether or not there is one. Some days can't be.
fn vacation(dice: &mut Dice, today: Date) -> Value {
    let days = match dice.below(10) {
        0..=2 => return json!("end_vacation"),
        3 => [-1, 0, 400][dice.below(3) as usize],
        4 => 20 + dice.below(40) as i64,
        _ => 1 + dice.below(9) as i64,
    };
    json!({ "go_on_vacation": { "back": (today + days.days()).to_string() } })
}

/// Makes some Routines, tiny or not, which an older version keeps without their place.
fn make_routines(dice: &mut Dice) -> impl Iterator<Item = Doing> + use<> {
    let ten = |name: &str| json!({ "exercise": name, "amount": { "minutes": 10 } });
    let routines: Vec<_> = (1..=1 + dice.below(4))
        .map(|id| {
            let exercises = match dice.below(4) {
                0 => json!([ten("walk")]),
                1 => json!([ten("treadmill")]),
                2 => json!([ten("walk"), ten("treadmill")]),
                _ => json!([ten("bicycle")]),
            };
            let after = json!({
                "id": id,
                "name": format!("Ficha {id}"),
                "exercises": exercises,
                "is_tiny": dice.percent(40),
                "place": dice.one_of(&PLACES),
            });
            Doing::Action(json!({ "write_routine": { "before": null, "after": after } }))
        })
        .collect();
    routines.into_iter()
}

/// Chooses a place for one of the Routines on `screen`, if there is one.
fn move_routine(number: u64, screen: &Value) -> Option<Value> {
    let mut dice = Dice::new(number);
    let all = screen["routines"].as_array().filter(|it| !it.is_empty())?;
    let before = &all[dice.below(all.len() as u64) as usize];
    let mut after = before.clone();
    after["place"] = dice.one_of(&PLACES).into();
    Some(json!({ "write_routine": { "before": before, "after": after } }))
}

/// Any setting. Many conflict with the others, and then nothing may change.
fn setting(dice: &mut Dice) -> Value {
    let near = |dice: &mut Dice, hour: i8| {
        let by = 5 * (dice.below(2 * 36 + 1) as i64 - 36);
        time(hour, 0, 0, 0).wrapping_add(by.minutes()).to_string()
    };
    match dice.below(13) {
        0..=2 => {
            let slot = dice.below(3) as usize;
            let at = near(dice, [11, 13, 19][slot]);
            let slot = ["before_work", "lunch", "after_work"][slot];
            json!({ "slot_time": { "slot": slot, "at": at } })
        }
        3 => {
            let minutes = [10, 15, 20, 30, 45][dice.below(5) as usize];
            json!({ "first_nudge": minutes })
        }
        4..=5 => {
            let days = [
                "monday",
                "tuesday",
                "wednesday",
                "thursday",
                "friday",
                "saturday",
                "sunday",
            ];
            let kind = dice.one_of(&["home", "office"]);
            json!({ "weekday": { "weekday": dice.one_of(&days), "kind": kind } })
        }
        6 => json!({ "movement_target": dice.below(9) }),
        7 => json!({ "water_target": dice.below(8) }),
        8 => {
            let which = dice.below(3) as usize;
            let at = near(dice, [13, 17, 21][which]);
            let which = ["midday", "afternoon", "evening"][which];
            json!({ "water_time": { "which": which, "at": at } })
        }
        9 => json!({ "meals_at": near(dice, 22) }),
        10 => json!({ "silent_from": near(dice, 0) }),
        11 => json!({ "note_in_every_nudge": dice.percent(50) }),
        _ => json!({ "silent_until": near(dice, 9) }),
    }
}

fn sets_time(action: &Value) -> bool {
    let set = action.get("set");
    set.is_some_and(|set| TIMES.iter().any(|name| set.get(name).is_some()))
}

/// What puts back what `set` changes, if that is a time, by the settings before.
fn putting_back(set: &Value, before: &Value) -> Option<Value> {
    let before = &before["settings"];
    let (name, value) = set["set"].as_object()?.iter().next()?;
    let was = match name.as_str() {
        "slot_time" => {
            let slot = value["slot"].as_str()?;
            json!({ "slot": slot, "at": before["slot_times"][slot] })
        }
        "water_time" => {
            let which = value["which"].as_str()?;
            json!({ "which": which, "at": before["water_times"][which] })
        }
        "first_nudge" | "meals_at" => before[name].clone(),
        "silent_from" => before["silence"]["from"].clone(),
        "silent_until" => before["silence"]["until"].clone(),
        _ => return None,
    };
    Some(json!({ "set": { name: was } }))
}

/// What the owner set, in minutes from 04:00, when their day begins.
#[derive(Clone)]
struct Set {
    slots: Vec<i64>,
    first_nudge: i64,
    water_target: u64,
    water: Vec<i64>,
    meals: i64,
    silent_until: i64,
    silent_from: i64,
}

fn into_day(at: Time) -> i64 {
    (i64::from(at.hour()) * 60 + i64::from(at.minute()) - 4 * 60).rem_euclid(24 * 60)
}

impl Set {
    /// From a screen, or as it was before anything could be set.
    fn read(screen: &Value) -> Self {
        let default = json!({
            "slot_times": { "before_work": "11:00", "lunch": "13:00", "after_work": "19:00" },
            "first_nudge": 15,
            "water_target": 2,
            "water_times": { "midday": "13:00", "afternoon": "17:00", "evening": "21:00" },
            "meals_at": "22:00",
            "silence": { "from": "00:00", "until": "10:30" },
        });
        let set = screen.get("settings").unwrap_or(&default);
        let at = |it: &Value| into_day(it.as_str().unwrap().parse().unwrap());
        let all = |it: &Value, names: [&str; 3]| names.iter().map(|name| at(&it[name])).collect();
        let slots = ["before_work", "lunch", "after_work"];
        Self {
            slots: all(&set["slot_times"], slots),
            first_nudge: set["first_nudge"].as_i64().unwrap(),
            water_target: set["water_target"].as_u64().unwrap(),
            water: all(&set["water_times"], ["midday", "afternoon", "evening"]),
            meals: at(&set["meals_at"]),
            silent_until: at(&set["silence"]["until"]),
            silent_from: match at(&set["silence"]["from"]) {
                0 => 24 * 60,
                from => from,
            },
        }
    }

    /// Whether a push at that time can be close to a Nudge for some slot.
    fn is_near_slot(&self, at: i64) -> bool {
        let mut slots = self.slots.iter();
        slots.any(|slot| (slot - self.first_nudge - 30..=slot + 45).contains(&at))
    }
}

fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap()
}

fn at(day: Date, time: Time, zone: &TimeZone) -> Zoned {
    day.to_datetime(time).to_zoned(zone.clone()).unwrap()
}

fn next_time(dice: &mut Dice, now: &Zoned, a_day: u64) -> Timestamp {
    if dice.percent(6) {
        // Away for a while, sometimes long enough for an Absence.
        let days = if dice.percent(15) {
            10 + dice.below(12)
        } else {
            1 + dice.below(2)
        };
        return now.timestamp() + SignedDuration::from_hours(24 * days as i64);
    }
    if dice.percent(50) {
        let (hour, minute) = BUSY_TIMES[dice.below(16) as usize];
        let busy = at(now.date(), time(hour, minute, 0, 0), now.time_zone());
        let near = busy.timestamp() + dice.minutes(20) - SignedDuration::from_mins(5);
        if near > now.timestamp() {
            return near;
        }
    }
    now.timestamp() + SignedDuration::from_secs(60 + dice.below(2 * 24 * 3600 / a_day) as i64)
}

impl Doing {
    /// `number` is that of no other step.
    fn draw(dice: &mut Dice, today: Date, number: u64) -> Self {
        let yesterday_or_today = |dice: &mut Dice| {
            let is_late = dice.percent(10);
            (if is_late { today - 1.day() } else { today }).to_string()
        };
        let action = match dice.below(100) {
            0..=6 => json!({ "check_in": "movement" }),
            7..=10 => json!({ "undo_check_in": "movement" }),
            11..=17 => {
                let day = today + (dice.below(3) as i64).days();
                let kind = dice.one_of(&["home", "office"]);
                json!({ "set_day": { "day": day.to_string(), "kind": kind } })
            }
            18..=27 => {
                let slot = dice.one_of(&["before_work", "lunch", "after_work"]);
                json!({ "answer": { "slot": slot } })
            }
            28..=30 => json!({ "answer": "skip" }),
            31..=34 => json!(UNWELL),
            35..=38 => json!("take_back_skip"),
            39..=43 | 59..=64 => json!(SET_OFF),
            44..=46 => json!(SHRINK),
            47..=58 => later(),
            65..=68 => {
                let text = format!("nota {number}");
                json!({ "write_fuel": { "id": number, "text": text, "original": "" } })
            }
            69..=74 => return Self::Phone(dice.below(3)),
            75 => return Self::PhoneGone(dice.below(3)),
            76..=84 => {
                let day = yesterday_or_today(dice);
                json!({ "add_bottle": { "day": day, "makes": 1 + dice.below(3) } })
            }
            85..=86 => {
                let day = yesterday_or_today(dice);
                json!({ "undo_bottle": { "day": day, "leaves": dice.below(2) } })
            }
            87..=91 => {
                let day = yesterday_or_today(dice);
                let answer = dice.one_of(&["yes", "kind_of", "no"]);
                json!({ "answer_meals": { "day": day, "answer": answer } })
            }
            _ => return Self::Opened,
        };
        Self::Action(action)
    }

    fn draw_without_movement(dice: &mut Dice, today: Date) -> Self {
        let today = today.to_string();
        match dice.below(4) {
            0 => {
                let makes = 1 + dice.below(3);
                Self::Action(json!({ "add_bottle": { "day": today, "makes": makes } }))
            }
            1 => Self::Action(json!({ "answer_meals": { "day": today, "answer": "yes" } })),
            _ => Self::Opened,
        }
    }

    fn event(&self, screen: &Value, now: &Zoned) -> Event {
        // An older version knows some only as a use of the app.
        let event = |action| {
            serde_json::from_value::<Action>(action).map_or(Event::AppOpened, Event::Owner)
        };
        match self {
            Self::Action(action) => event(action.clone()),
            Self::AnswerTwoDays(days) if proposes_two_days(screen) => {
                event(json!({ "set": { "movement_target": days } }))
            }
            Self::AnswerTwoDays(_) => Event::AppOpened,
            Self::Undo => match last_counted(screen) {
                Some(it) if it == "check_in" => event(json!({ "undo_check_in": "movement" })),
                Some(it) => event(json!({ "undo_workout": it["workout"]["id"] })),
                None => Event::AppOpened,
            },
            Self::Track => with_set(screen, now).map_or(Event::AppOpened, |workout| {
                event(json!({ "save_workout": workout }))
            }),
            Self::Move(number) => move_routine(*number, screen).map_or(Event::AppOpened, event),
            // `Life` knows what to set.
            Self::Opened | Self::SetBack => Event::AppOpened,
            Self::Phone(it) => Event::PhoneSaved(SubscriptionFingerprint(*it)),
            Self::PhoneGone(it) => Event::PhoneGone(SubscriptionFingerprint(*it)),
        }
    }

    fn is_use(&self) -> bool {
        !matches!(self, Self::Phone(_) | Self::PhoneGone(_))
    }

    fn sets(&self) -> bool {
        matches!(self, Self::SetBack)
            || matches!(self, Self::Action(action) if action.get("set").is_some())
    }

    fn sets_time(&self) -> bool {
        matches!(self, Self::Action(action) if sets_time(action))
    }
}

/// What a version did for one owner: lines of a kind and a text.
type Record = Vec<(String, String)>;

/// Where a newer version takes over.
#[derive(Clone)]
struct Handover {
    state: String,
    wake: Option<Timestamp>,
    /// How many lines the record had by then.
    lines: usize,
}

#[derive(Default)]
struct Totals {
    counts: BTreeMap<String, usize>,
    problems: BTreeMap<String, (usize, Vec<String>)>,
}

impl Totals {
    fn count(&mut self, what: &str) {
        *self.counts.entry(what.to_owned()).or_default() += 1;
    }

    fn problem(&mut self, what: &str, example: String) {
        let (count, examples) = self.problems.entry(what.to_owned()).or_default();
        *count += 1;
        if examples.len() < EXAMPLES {
            examples.push(example);
        }
    }

    fn add(&mut self, other: Self) {
        for (what, count) in other.counts {
            *self.counts.entry(what).or_default() += count;
        }
        for (what, (count, examples)) in other.problems {
            let (all, shown) = self.problems.entry(what).or_default();
            *all += count;
            shown.extend(examples);
            shown.truncate(EXAMPLES);
        }
    }
}

/// Precomputed rules for one push message: whether a note uses shared wordings, and what each
/// wording number needs of the Routine.
struct MessageWords {
    shares_with_note: bool,
    wordings: Vec<(u64, Vec<Fits>)>,
}

static PUSH_WORDS: std::sync::LazyLock<BTreeMap<String, MessageWords>> =
    std::sync::LazyLock::new(|| {
        let locale: Value = serde_json::from_str(&names_now(LOCALE)).unwrap();
        let mut by_name = BTreeMap::new();
        for (name, words) in locale["push"].as_object().unwrap() {
            let shares_with_note = !words.to_string().contains("_with_note");
            let mut wordings = Vec::new();
            for (key, value) in words.as_object().unwrap() {
                let number = key.strip_prefix("wording_").unwrap().parse().unwrap();
                let lower = value.to_string().to_lowercase();
                let mut needed: Vec<_> = NAMES_A_PLACE
                    .iter()
                    .filter(|(it, _)| lower.contains(it))
                    .map(|(_, fits)| *fits)
                    .collect();
                if name.contains("comeback")
                    && ["dez", "10"]
                        .iter()
                        .any(|it| lower.contains(&format!("{it} minutos")))
                {
                    needed.push(is_ten_minutes);
                }
                wordings.push((number, needed));
            }
            by_name.insert(
                name.clone(),
                MessageWords {
                    shares_with_note,
                    wordings,
                },
            );
        }
        by_name
    });

/// The words of each message, and when each of its wordings came. Those that messages share with
/// one of the owner's notes take turns of their own.
#[derive(Default)]
struct Wordings {
    /// By the name in the locale file.
    turns: BTreeMap<&'static str, WordingTurns>,
}

#[derive(Default)]
struct WordingTurns {
    count: usize,
    /// The last turn of each wording.
    last: BTreeMap<u64, usize>,
    /// Since which turn each fits the Routine without a break.
    fits_since: BTreeMap<u64, usize>,
}

impl Wordings {
    fn new() -> Self {
        Self::default()
    }

    /// What is wrong with these words of a push about that Routine, if anything.
    fn take(
        &mut self,
        message: &str,
        wording: u64,
        has_note: bool,
        about: Option<&Value>,
    ) -> Option<&'static str> {
        let all = &*PUSH_WORDS;
        let (name, entry) = if has_note && all[message].shares_with_note {
            ("with_note", &all["with_note"])
        } else {
            let (key, val) = all.get_key_value(message).unwrap();
            (key.as_str(), val)
        };
        let turns = self.turns.entry(name).or_default();
        turns.count += 1;
        let now = turns.count;
        for (number, needed) in &entry.wordings {
            if needed.iter().all(|fits| about.is_some_and(fits)) {
                turns.fits_since.entry(*number).or_insert(now);
            } else {
                turns.fits_since.remove(number);
            }
        }
        if !turns.fits_since.contains_key(&wording) {
            return Some("words about a place that the Routine isn't for, or no words at all");
        }
        let last = turns.last.insert(wording, now)?;
        let is_left_out = |(it, since): (&u64, &usize)| {
            *since <= last && turns.last.get(it).is_none_or(|turn| *turn < last)
        };
        let is_early = turns.fits_since.iter().any(is_left_out);
        is_early.then_some("a wording that comes again before the others")
    }
}

fn is_in_one(vacations: &BTreeMap<Date, Date>, day: Date) -> bool {
    let mut all = vacations.iter();
    all.any(|(began, back)| (*began..*back).contains(&day))
}

/// What the owner knows that the Target Review goes by, since their first day.
struct Review {
    first_day: Date,
    moved: BTreeSet<Date>,
    /// On which they used the app. The first day counts as one.
    used: BTreeSet<Date>,
    /// The days back of all Vacations, by the day each began on.
    vacations: BTreeMap<Date, Date>,
    /// On which two days a week were proposed.
    proposed: BTreeSet<Date>,
}

impl Review {
    fn new(first_day: Date) -> Self {
        Self {
            first_day,
            moved: BTreeSet::new(),
            used: BTreeSet::from([first_day]),
            vacations: BTreeMap::new(),
            proposed: BTreeSet::new(),
        }
    }

    fn learn(&mut self, screen: &Value, today: Date, is_use: bool) {
        if screen["checked_in"] == true {
            self.moved.insert(today);
        } else {
            self.moved.remove(&today);
        }
        if is_use {
            self.used.insert(today);
        }
    }

    /// Whether three days a week were too many. `None` until enough weeks went by.
    fn finds_too_much(&self, today: Date) -> Option<bool> {
        // The two weeks of an Absence begin anew with each day back that has come.
        let backs = self.vacations.values().filter(|back| **back <= today);
        let used: BTreeSet<_> = self.used.iter().chain(backs).collect();
        let used: Vec<_> = used.into_iter().collect();
        let absent: BTreeSet<Date> = used
            .windows(2)
            .filter(|uses| (*uses[1] - *uses[0]).get_days() >= ABSENT_AFTER_DAYS)
            .flat_map(|uses| {
                let after = uses[0].series(1.day()).skip(1);
                after.take_while(|day| day < uses[1])
            })
            .collect();
        let is_on_vacation = |day: &Date| is_in_one(&self.vacations, *day);
        let days: Vec<_> = self.first_day.series(1.day()).take(500).collect();
        let is_monday = |day: &&Date| day.weekday() == jiff::civil::Weekday::Monday;
        let from = days.iter().position(|day| is_monday(&day)).unwrap();
        let weeks = days[from..].chunks_exact(7).filter(|week| week[6] < today);
        let met: Vec<bool> = weeks
            .filter(|week| {
                !week
                    .iter()
                    .any(|day| absent.contains(day) || is_on_vacation(day))
            })
            .map(|week| week.iter().filter(|day| self.moved.contains(day)).count() >= 3)
            .take(REVIEWED_WEEKS)
            .collect();
        let count = met.iter().filter(|it| **it).count();
        (met.len() == REVIEWED_WEEKS).then_some(count < REVIEWED_WEEKS / 2)
    }

    /// What must not be on this `screen`, which follows the owner's own doing if `is_use`.
    fn problem_on(&mut self, screen: &Value, today: Date, is_use: bool) -> Option<&'static str> {
        self.learn(screen, today, is_use);
        let is_known = self.proposed.contains(&today);
        let has_own_target = !screen["settings"]["movement_target"].is_null();
        let is_due = |it: &Self| {
            !has_own_target
                // It stands for the rest of its day, also if a Workout of a past week counts late.
                && (is_known
                    || it.proposed.len() < MOST_DAYS_PROPOSING
                        && it.finds_too_much(today) == Some(true))
        };
        if !proposes_two_days(screen) {
            return None;
        }
        if !is_known && !is_use {
            return Some("two days a week that no use of the app brought");
        }
        if !is_due(self) {
            return Some("two days a week without a reason, after an answer or too often");
        }
        self.proposed.insert(today);
        None
    }
}

/// One owner's time with one version.
struct Life<'a> {
    owner: &'a Owner,
    state: State,
    wake: Option<Timestamp>,
    now: Zoned,
    /// The last day the owner used the app.
    used: Date,
    /// The time of the last Nudge for Movement.
    last_nudge: Option<Timestamp>,
    /// What came on each day.
    came: BTreeMap<Date, Vec<String>>,
    /// What was set on each day that had a push.
    set: BTreeMap<Date, Set>,
    /// The days back of all Vacations, by the day each began on.
    vacations: BTreeMap<Date, Date>,
    /// The Workout that runs, as the owner knows it, and when it ends if they forget it.
    workout: Option<Training>,
    /// The last one that counts though they forgot it, with its day.
    forgotten: Option<(u64, Date)>,
    /// Days that something other than an alarm happened on, or that travelling touched.
    eventful: BTreeSet<Date>,
    /// The bottles and the answer about meals, as the owner knows them.
    bottles: BTreeMap<Date, u64>,
    ate: BTreeSet<Date>,
    wordings: Wordings,
    /// What puts back the last time that the owner set.
    set_back: Option<Value>,
    /// `None` if another version may have begun with it.
    review: Option<Review>,
    record: Record,
    history: Vec<String>,
    totals: &'a mut Totals,
}

struct Training {
    id: u64,
    day: Date,
    has_sets: bool,
    ends: Timestamp,
    day_ends: Timestamp,
}

impl Training {
    /// The one that ran when another version took over.
    fn stored(state: &str) -> Option<Self> {
        let state: Value = serde_json::from_str(state).unwrap();
        let mut all = state.get("workouts")?.as_array()?.iter();
        let it = all.find(|it| it["finished"].is_null())?;
        let time = |name: &str| it[name].as_str().map(|it| it.parse::<Timestamp>().unwrap());
        let day_ends = time("day_ends")?;
        let exercises = it["exercises"].as_array().into_iter().flatten();
        let of_sets = |name: &str| {
            let all = exercises.clone().filter_map(|it| it[name].as_array());
            all.flatten().cloned().collect::<Vec<_>>()
        };
        let has_sets = of_sets("sets").iter().any(Value::is_object);
        let changed = of_sets("changed").iter().filter_map(Value::as_i64).max();
        let changed = changed.map(|it| Timestamp::from_millisecond(it).unwrap());
        let last = changed.max(time("started"))?;
        Some(Self {
            id: it["id"].as_u64()?,
            day: it["day"].as_str()?.parse().ok()?,
            has_sets,
            ends: day_ends.min(last + SignedDuration::from_hours(3)),
            day_ends,
        })
    }
}

impl<'a> Life<'a> {
    fn live(
        owner: &'a Owner,
        from: Option<Handover>,
        totals: &'a mut Totals,
    ) -> (Record, Handover) {
        let first = if from.is_some() {
            owner.updates_before
        } else {
            0
        };
        let start = &owner.steps[first].at;
        let state = from.as_ref().map_or_else(State::default, |from| {
            serde_json::from_str(&from.state).expect("a new version reads what an old one stored")
        });
        let is_new = from.is_none();
        let workout = from.as_ref().and_then(|from| Training::stored(&from.state));
        let review = from.is_none().then(|| Review::new(day_of(start)));
        let mut life = Self {
            owner,
            state,
            wake: from.and_then(|from| from.wake),
            now: start.clone(),
            used: day_of(start),
            last_nudge: None,
            came: BTreeMap::new(),
            set: BTreeMap::new(),
            vacations: BTreeMap::new(),
            workout,
            forgotten: None,
            eventful: BTreeSet::new(),
            bottles: BTreeMap::new(),
            ate: BTreeSet::new(),
            wordings: Wordings::new(),
            set_back: None,
            review,
            record: Vec::new(),
            history: Vec::new(),
            totals,
        };
        // Some are new owners. The others began before there was a welcome.
        if is_new && owner.seed.is_multiple_of(10) {
            life.go_through_welcome();
        }
        let mut handover = life.handover();
        for (number, step) in owner.steps.iter().enumerate().skip(first) {
            life.alarms_until(step.at.timestamp());
            if number == owner.updates_before {
                handover = life.handover();
            }
            life.take(step);
        }
        life.look_back(&owner.steps[first].at);
        life.count_review();
        (life.record, handover)
    }

    /// Weeks before the first step, in which nothing may come. What follows must hold as for
    /// whoever just arrived. An older version may know of no welcome.
    fn go_through_welcome(&mut self) {
        let state: State = serde_json::from_value(json!({"welcome": {"at": "about"}})).unwrap();
        if screen_json(&state, &self.now)["welcome"].is_null() {
            return;
        }
        self.state = state;
        let start = self.now.clone();
        for days in (1..30).rev() {
            self.now = &start - days.days();
            let is_opened = days % 9 == 0;
            for event in [Event::AlarmFired, Event::AppOpened] {
                if (event == Event::AlarmFired || is_opened)
                    && (!self.handle(event).is_empty() || self.wake.is_some())
                {
                    self.problem("something planned or sent before the welcome was over");
                }
            }
        }
        self.now = start;
        let end = serde_json::from_value(json!("end_welcome")).unwrap();
        if !self.handle(Event::Owner(end)).is_empty() {
            self.problem("a push at the end of the welcome");
        }
        self.totals.count("welcomes");
    }

    fn handover(&self) -> Handover {
        Handover {
            state: serde_json::to_string(&self.state).unwrap(),
            wake: self.wake,
            lines: self.record.len(),
        }
    }

    fn alarms_until(&mut self, until: Timestamp) {
        let mut at_once = 0;
        while let Some(wake) = self.wake {
            let (fires, twice) = self.owner.alarm(wake);
            let fires = fires.max(self.now.timestamp());
            if fires >= until {
                return;
            }
            at_once = if fires == self.now.timestamp() {
                at_once + 1
            } else {
                0
            };
            if at_once > MOST_AT_ONCE {
                self.problem("alarms that never end");
                self.wake = None;
                return;
            }
            if fires.duration_since(wake) > SignedDuration::from_mins(1) {
                // While its alarm is late.
                let now = wake.max(self.now.timestamp()) + SignedDuration::from_secs(30);
                self.now = now.min(fires).to_zoned(self.now.time_zone().clone());
                self.try_settings();
            }
            self.now = fires.to_zoned(self.now.time_zone().clone());
            self.alarm();
            self.try_settings();
            let again = fires + SignedDuration::from_secs(30);
            if twice && again < until {
                self.now = again.to_zoned(self.now.time_zone().clone());
                self.alarm();
            }
        }
    }

    /// A Workout that the owner forgot counts from its end, whether or not the alarm came.
    fn forget_workout(&mut self) {
        let now = self.now.timestamp();
        let Some(over) = self.workout.take_if(|it| it.ends <= now) else {
            return;
        };
        let shown = screen_json(&self.state, &self.now);
        let is_today = over.day == day_of(&self.now);
        if over.has_sets {
            self.totals.count("forgotten Workouts that count");
            self.forgotten = Some((over.id, over.day));
            if let Some(review) = &mut self.review {
                review.moved.insert(over.day);
            }
            if is_today && shown["checked_in"] != true {
                self.problem("a forgotten Workout with sets that doesn't count");
            }
        } else if shown["counted"]
            .to_string()
            .contains(&format!("\"id\":{},", over.id))
        {
            self.problem("a forgotten Workout without sets that counts");
        }
    }

    fn alarm(&mut self) {
        self.note("alarm");
        self.forget_workout();
        let pushes = self.handle(Event::AlarmFired);
        let shown = screen(&self.state, &self.now);
        let after = serde_json::to_value(&shown).unwrap();
        self.look_at_review(&shown, &after, false);
        let mut others = 0;
        if self.is_on_vacation() && !pushes.is_empty() {
            self.problem("a push during a Vacation");
        }
        for push in &pushes {
            // Only an alarm that is hours late brings the morning's together with another.
            others += usize::from(!MORNING.contains(&name(push).as_str()));
            self.check(push, &shown, &after);
        }
        if others > 1 {
            self.problem("two pushes at the same moment");
        }
        if self.wake.is_none() {
            self.problem("no next alarm");
        }
    }

    fn take(&mut self, step: &Step) {
        if step.at.time_zone() != self.now.time_zone() {
            for day in [day_of(&self.now), day_of(&step.at)] {
                self.eventful
                    .extend((-1..=1).map(|by: i64| day + by.days()));
            }
        }
        self.now = step.at.clone();
        self.forget_workout();
        let today = day_of(&self.now);
        self.eventful.insert(today);
        if step.doing.is_use() {
            self.used = self.used.max(today);
        }
        if let Doing::Action(action) = &step.doing {
            self.learn(action, today);
        }
        self.note(&format!("{:?}", step.doing));
        // Any event follows the phone to another time zone.
        let before_setting = step
            .doing
            .sets()
            .then(|| handle(self.state.clone(), &self.now, Event::AppOpened));
        let before = screen_json(&self.state, &self.now);
        let set_back = self.set_back.take();
        let event = match (&step.doing, &set_back) {
            (Doing::SetBack, Some(set)) => Doing::Action(set.clone()).event(&before, &self.now),
            (doing, _) => doing.event(&before, &self.now),
        };
        if let Doing::Action(action) = &step.doing {
            self.set_back = putting_back(action, &before);
        }
        if matches!(step.doing, Doing::Move(_)) {
            self.check_place(&event);
        }
        if matches!(step.doing, Doing::Track)
            && self.is_training()
            && with_set(&before, &self.now).is_some()
        {
            let ends = self.now.timestamp() + SignedDuration::from_hours(3);
            let workout = self.workout.as_mut().unwrap();
            workout.ends = ends.min(workout.day_ends);
            workout.has_sets = true;
            self.totals.count("sets tracked");
        }
        let pushes = self.handle(event);
        let shown = screen(&self.state, &self.now);
        let after = serde_json::to_value(&shown).unwrap();
        self.look_at_review(&shown, &after, step.doing.is_use());
        if matches!(step.doing, Doing::Undo) && last_counted(&before).is_some() {
            let counted = |screen: &Value| screen["counted"].as_array().unwrap().clone();
            let (mut left, now) = (counted(&before), counted(&after));
            left.pop();
            if left != now || after["checked_in"] == left.is_empty() {
                self.problem("undoing that takes back something else");
            }
            self.totals.count("undone");
        }
        if let Some(before) = before_setting {
            self.check_setting(&before, &after);
        }
        let is_covered = after["back_on"].is_string();
        if is_covered != self.is_on_vacation() {
            self.problem("a Vacation that isn't as the owner said");
        }
        if (format!("{:?}", shown.situation(&self.now)) == "Workout") != self.is_training() {
            self.problem("a Workout that isn't as the owner said");
        }
        if !pushes.is_empty() {
            self.problem("a push at once");
        }
        let situation = format!("{} {:?}", self.now, shown.situation(&self.now));
        self.record
            .push(("situation".to_owned(), situation_now(&situation)));
    }

    /// What if the owner opened the app now and set a time? Changes nothing.
    fn try_settings(&mut self) {
        let mut dice = Dice::new(self.owner.seed ^ self.now.timestamp().as_second() as u64);
        if !dice.percent(TRIES_PERCENT) {
            return;
        }
        let moves = Doing::Move(dice.below(1000));
        self.check_place(&moves.event(&screen_json(&self.state, &self.now), &self.now));
        let opened = handle(self.state.clone(), &self.now, Event::AppOpened);
        for _ in 0..TRIES {
            let mut time = || loop {
                let set = json!({ "set": setting(&mut dice) });
                if sets_time(&set) {
                    return set;
                }
            };
            let (first, second) = (time(), time());
            self.try_time(&opened, &first, &second);
        }
    }

    /// Choosing a place changes what pushes say, but not which ones come, or when. Changes nothing.
    fn check_place(&mut self, set: &Event) {
        let opened = handle(self.state.clone(), &self.now, Event::AppOpened);
        let after = handle(self.state.clone(), &self.now, set.clone());
        self.totals.count("places set");
        self.check_nothing_at_once(&opened, &after);
        if two_days(opened, &self.now) != two_days(after, &self.now) {
            self.note(&format!("{set:?}"));
            self.problem("a place that changes which pushes come, or when");
        }
    }

    /// Whoever sets a time and then sets it back gets the same pushes as if they hadn't. If they
    /// then set another, they get the same as if they had set only that. None of it comes at once.
    fn try_time(&mut self, opened: &Outcome, first: &Value, second: &Value) {
        let event = |action: &Value| serde_json::from_value(action.clone()).map(Event::Owner);
        let before = screen_json(&opened.state, &self.now);
        let back = putting_back(first, &before);
        let (Ok(set), Ok(back)) = (event(first), event(&back.unwrap_or_default())) else {
            // An older version knows none.
            return;
        };
        let now = self.now.clone();
        self.check_nothing_at_once(opened, &handle(opened.state.clone(), &now, set.clone()));
        let is_same = first["set"]["slot_time"]["slot"] == second["set"]["slot_time"]["slot"];
        let is_slot = !first["set"]["slot_time"].is_null();
        for minutes in [0, 4, 25] {
            let later = &now + SignedDuration::from_mins(minutes);
            let is_quiet = |life: &Outcome| life.next_wake.is_none_or(|it| it > later.timestamp());
            let away = handle(opened.state.clone(), &now, set.clone());
            // An alarm in between can send what the other life then has at another time.
            if !is_quiet(opened) || !is_quiet(&away) {
                return;
            }
            let left = handle(opened.state.clone(), &later, Event::AppOpened);
            let returned = handle(away.state.clone(), &later, back.clone());
            self.compare(
                &format!("{first}, and back after {minutes} minutes"),
                two_days(left, &later),
                two_days(returned, &later),
            );
            if let (true, true, Ok(second)) = (is_same, is_slot, event(second)) {
                let straight = handle(opened.state.clone(), &later, second.clone());
                let detour = handle(away.state, &later, second.clone());
                let set = |life: &Outcome| screen_json(&life.state, &later)["settings"].take();
                // It can conflict with only one of them.
                if set(&straight) == set(&detour) {
                    self.compare(
                        &format!("{first}, and {second:?} after {minutes} minutes"),
                        two_days(straight, &later),
                        two_days(detour, &later),
                    );
                }
            }
        }
    }

    /// The pushes of an owner who went straight to what they wanted, and of one who took a detour.
    fn compare(&mut self, what: &str, straight: Vec<String>, mut detour: Vec<String>) {
        self.totals.count("times set after another");
        // The Meal Question keeps the time it had meanwhile on a day that had none.
        let is_meals = |push: &String| push.contains(" meals ");
        let day = |push: &String| push[..10].to_owned();
        let asked: Vec<_> = straight.iter().filter(|it| is_meals(it)).map(day).collect();
        detour.retain(|it| straight.contains(it) || !is_meals(it) || asked.contains(&day(it)));
        if straight != detour {
            let only = |one: &[String], other: &[String]| {
                let only = one.iter().filter(|it| !other.contains(it));
                only.cloned().collect::<Vec<_>>().join("\n      ")
            };
            let (loses, adds) = (only(&straight, &detour), only(&detour, &straight));
            self.note(&format!("{what}\n      loses {loses}\n      adds {adds}"));
            self.problem("a time set after another that changes pushes");
        }
    }

    /// A late alarm may bring what was due before a setting, but nothing else.
    fn check_nothing_at_once(&mut self, before: &Outcome, after: &Outcome) {
        let due = |life: &Outcome| -> Vec<String> {
            let pushes = handle(life.state.clone(), &self.now, Event::AlarmFired).pushes;
            pushes.iter().map(name).collect()
        };
        let (was_due, is_due) = (due(before), due(after));
        if is_due.iter().any(|it| !was_due.contains(it)) {
            self.note(&format!("  due {is_due:?} instead of {was_due:?}"));
            self.problem("a setting that sends something at once");
        }
    }

    /// What no setting may do.
    fn check_setting(&mut self, opened: &Outcome, after: &Value) {
        let before = &screen_json(&opened.state, &self.now);
        let was_flipped = before["days"][0] != after["days"][0];
        if before["comeback"] != after["comeback"] && !was_flipped {
            self.problem("a setting that brings or ends a Comeback");
        }
        let untouched = [
            "checked_in",
            "workout",
            "answer",
            "back_on",
            "bottles",
            "meal_answer",
            "days_moved",
            "last_celebration",
            "note_of_day",
        ];
        if untouched.iter().any(|it| before[it] != after[it]) {
            self.problem("a setting that changes what the owner did");
        }
        self.totals
            .count(if before["settings"] == after["settings"] {
                "settings that conflict or change nothing"
            } else {
                "settings changed"
            });
    }

    fn look_at_review(&mut self, shown: &Screen, screen: &Value, is_use: bool) {
        // Also after a check-in, which takes the place of the Vacation on the home.
        let is_asked = shown.proposal(&self.now).is_some();
        if is_asked && self.is_on_vacation() {
            self.problem("a Proposal during a Vacation");
        }
        let today = day_of(&self.now);
        if let Some(review) = &mut self.review {
            review.vacations.clone_from(&self.vacations);
        }
        let review = self.review.as_mut();
        if let Some(problem) = review.and_then(|it| it.problem_on(screen, today, is_use)) {
            self.problem(problem);
        }
    }

    fn count_review(&mut self) {
        let today = day_of(&self.now);
        let Some(review) = &self.review else {
            return;
        };
        let what = match review.finds_too_much(today) {
            Some(false) => "Target Reviews that found nothing to say",
            Some(true) if review.proposed.is_empty() => {
                "Target Reviews after a target of their own, or still waiting"
            }
            Some(true) => "Target Reviews that proposed two days",
            None => return,
        };
        self.totals.count(what);
    }

    fn learn(&mut self, action: &Value, today: Date) {
        if let Some(it) = action.get("go_on_vacation") {
            let back = it["back"].as_str().unwrap().parse().unwrap();
            // No other day can be the day back.
            if today < back && back <= today + 1.year() {
                let began = self.runs_since().unwrap_or(today);
                self.vacations.insert(began, back);
            }
        }
        if action == "end_vacation"
            && let Some(began) = self.runs_since()
        {
            if today <= began {
                self.vacations.remove(&began);
            } else {
                self.vacations.insert(began, today);
            }
        }
        self.learn_workout(action);
        let is_today = |it: &Value| it["day"] == today.to_string();
        if let Some(it) = action.get("add_bottle").filter(|it| is_today(it)) {
            self.bottles.insert(today, it["makes"].as_u64().unwrap());
        }
        if let Some(it) = action.get("undo_bottle").filter(|it| is_today(it)) {
            self.bottles.insert(today, it["leaves"].as_u64().unwrap());
        }
        if action.get("answer_meals").is_some_and(is_today) {
            self.ate.insert(today);
        }
    }

    fn learn_workout(&mut self, action: &Value) {
        if let Some(id) = action["start_workout"]["id"].as_u64()
            && serde_json::from_value::<Action>(action.clone()).is_ok()
            && !self.is_training()
        {
            let day_ends = day_of(&self.now) + 1.day();
            let day_ends = at(day_ends, time(4, 0, 0, 0), self.now.time_zone()).timestamp();
            let forgotten = self.now.timestamp() + SignedDuration::from_hours(3);
            self.workout = Some(Training {
                id,
                day: day_of(&self.now),
                has_sets: false,
                ends: forgotten.min(day_ends),
                day_ends,
            });
            self.totals.count("Workouts");
        }
        let finished = &action["finish_workout"]["id"];
        let ended = finished
            .as_u64()
            .or(action["discard_workout"]["id"].as_u64());
        if ended.is_some() && self.workout.as_ref().map(|it| it.id) == ended {
            self.workout = None;
        }
        if let Some(id) = action["discard_workout"]["id"].as_u64() {
            self.discard_forgotten(id);
        }
        if finished.is_u64()
            && let Some(review) = &mut self.review
        {
            let day = action["finish_workout"]["day"].as_str().unwrap();
            review.moved.insert(day.parse().unwrap());
        }
    }

    /// One that had ended by itself no longer counts for its day, unless something else does.
    fn discard_forgotten(&mut self, id: u64) {
        let Some((_, day)) = self.forgotten.take_if(|it| it.0 == id) else {
            return;
        };
        self.totals.count("forgotten Workouts that were discarded");
        let state = serde_json::to_value(&self.state).unwrap();
        let has = |what: &str, is_it: &dyn Fn(&Value) -> bool| {
            let mut all = state[what].as_array().into_iter().flatten();
            all.any(|it| it["day"] == day.to_string() && is_it(it))
        };
        let counts = has("check_ins", &|it| it["habit"] == "movement")
            || has("workouts", &|it| {
                it["id"] != id && !it["finished"].is_null()
            });
        if let Some(review) = self.review.as_mut().filter(|_| !counts) {
            review.moved.remove(&day);
        }
    }

    fn is_training(&self) -> bool {
        let workout = self.workout.as_ref();
        workout.is_some_and(|it| it.ends > self.now.timestamp())
    }

    /// The day on which the Vacation began that runs now.
    fn runs_since(&self) -> Option<Date> {
        let (began, back) = self.vacations.last_key_value()?;
        (day_of(&self.now) < *back).then_some(*began)
    }

    fn is_on_vacation(&self) -> bool {
        self.runs_since().is_some()
    }

    /// Stores the state and reads it back, as the backend does.
    fn handle(&mut self, event: Event) -> Vec<Push> {
        let state = std::mem::take(&mut self.state);
        let Outcome {
            state,
            pushes,
            next_wake,
            ..
        } = handle(state, &self.now, event);
        self.state = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        self.wake = next_wake;
        for push in &pushes {
            let kind = name(push);
            self.totals.count(&kind);
            self.note(&format!("  sent {kind}"));
            let wording = u64::from(push.wording);
            let screen = screen_json(&self.state, &self.now);
            let about = about(&kind, &screen);
            let has_note = push.note.is_some();
            if let Some(problem) = self.wordings.take(&kind, wording, has_note, about) {
                self.problem(problem);
            }
            // Another wording is a difference of its own, so that one doesn't hide the other.
            let line = format!("{} {kind} {wording}", self.now);
            self.record.push(("wording".to_owned(), line));
            let sent = without_wording(push);
            let line = format!("{} {sent} {:?}", self.now, push.useful_for);
            self.record.push((kind.clone(), line));
        }
        pushes
    }

    /// What must hold for every push.
    fn check(&mut self, push: &Push, shown: &Screen, screen: &Value) {
        let name = name(push);
        let now = self.now.timestamp();
        let today = day_of(&self.now);
        let at = into_day(self.now.time());
        let set = Set::read(screen);
        let is_nudge = name.starts_with("nudge");
        let is_for_movement = is_nudge || name == "question" || name == "comeback";

        let ends = now + SignedDuration::try_from(push.useful_for).unwrap();
        let last = (ends - SignedDuration::from_secs(1)).to_zoned(self.now.time_zone().clone());
        let silence_begins = today.to_datetime(time(4, 0, 0, 0)) + set.silent_from.minutes();
        let silence_begins = silence_begins.to_zoned(self.now.time_zone().clone());
        let is_silent = at < set.silent_until || at >= set.silent_from;
        if is_silent || ends > silence_begins.unwrap().timestamp() {
            self.problem("a push in the silent hours");
        }
        let sleeps = |at: &Zoned| format!("{:?}", shown.situation(at)) == "Night";
        if is_nudge && (sleeps(&self.now) || sleeps(&last)) {
            self.problem("a Nudge for Movement that finds Mavie asleep");
        }
        if push.useful_for.is_zero() {
            self.problem("a push that is worth nothing");
        }
        let last_back = self.vacations.values().max().copied();
        // Before that day comes, there is no push at all.
        let is_new_start = |after: i32| last_back.is_some_and(|it| (today - it).get_days() < after);
        let is_absent =
            (today - self.used).get_days() >= ABSENT_AFTER_DAYS && !is_new_start(ABSENT_AFTER_DAYS);
        if name == "weekly" && is_new_start(ABSENT_AFTER_DAYS) {
            self.problem("a Weekly Message that follows from a Vacation");
        }
        if name.ends_with("comeback") && is_new_start(LAPSE_DAYS) {
            self.problem("a Comeback that follows from a Vacation");
        }
        if is_absent != (name == "weekly") {
            self.problem("another push than the Weekly Message in an Absence, or that one outside");
        }
        if is_for_movement && (screen["checked_in"] == true || screen["answer"] == "skip") {
            self.problem("Movement after a check-in or a skip");
        }
        if is_for_movement && self.is_training() {
            self.problem("a push about Movement during a Workout");
        }
        let later = later_on(screen);
        let back_at = later["back_at"].as_str();
        let back_at = back_at.map(|it| it.parse::<Timestamp>().unwrap());
        if later["ended"] == false && back_at.is_some_and(|back_at| back_at > now) {
            self.problem("a push during a Later");
        }
        let is_close = self
            .last_nudge
            .is_some_and(|last| now.duration_since(last) < HALF_AN_HOUR);
        if !is_for_movement && name != "weekly" && is_close {
            self.problem("another habit soon after a Nudge for Movement");
        }
        if name == "meals" {
            if at < set.meals {
                self.problem("the Meal Question before its time");
            }
            if self.ate.contains(&today) {
                self.problem("the Meal Question after an answer");
            }
        }
        if let Some(part) = WATER.iter().position(|it| *it == name) {
            let until = set.water.get(part + 1).copied().unwrap_or(set.meals);
            if at < set.water[part] || into_day(last.time()) >= until {
                self.problem("water outside its part of the day");
            }
            let needed = match part {
                0 => 1,
                1 => (set.water_target / 2).max(1),
                _ => set.water_target,
            };
            if self.bottles.get(&today).is_some_and(|it| *it >= needed) {
                self.problem("water without being behind");
            }
        }
        self.set.insert(today, set);
        let came = self.came.entry(today).or_default();
        let is_second = !is_nudge && came.contains(&name);
        came.push(name);
        if is_second {
            self.problem("the same push twice in a day");
        }
        if is_nudge {
            self.last_nudge = Some(now);
        }
    }

    /// On a day that the owner didn't touch, with alarms on time, all that belongs to it came.
    fn look_back(&mut self, start: &Zoned) {
        let (first, last) = (day_of(start), day_of(&self.now));
        let days = first.series(1.day()).take_while(|day| *day < last);
        let used: Vec<Date> = self
            .owner
            .steps
            .iter()
            .filter(|step| step.doing.is_use())
            .map(|step| day_of(&step.at))
            .collect();
        for day in days {
            self.totals.count("days");
            let backs = self.vacations.values();
            let last_used = used.iter().chain(backs).filter(|it| **it <= day);
            let last_used = last_used.max().unwrap_or(&first);
            let is_absent = (day - *last_used).get_days() >= ABSENT_AFTER_DAYS;
            if is_in_one(&self.vacations, day) {
                self.totals.count("days of a Vacation");
                continue;
            }
            // The first day after an update can be half over.
            let is_plain = day > first + 1.day() && !self.eventful.contains(&day) && !is_absent;
            if self.owner.alarms != Alarms::OnTime || !is_plain {
                continue;
            }
            self.totals.count("untouched days");
            let came = self.came.get(&day).cloned().unwrap_or_default();
            let count = |is: fn(&str) -> bool| came.iter().filter(|it| is(it)).count();
            let asked = count(|it| it == "question" || it == "comeback");
            let nudges = count(|it| it.starts_with("nudge"));
            let set = self.set.get(&day).cloned();
            let set = set.unwrap_or_else(|| Set::read(&json!({})));
            let has = |name: &str| came.iter().any(|came| came == name);
            // Around a slot they give way, as the one at midday does to lunch.
            let mut water = WATER.iter().zip(&set.water);
            let has_water = water.all(|(name, at)| has(name) || set.is_near_slot(*at));
            let has_movement = matches!((asked, nudges), (0, 0) | (1, 4));
            if !(has_water && has("meals") && has_movement) {
                self.history = vec![format!("{day} only had {came:?}")];
                self.problem("something missing on an untouched day");
            }
        }
    }

    fn note(&mut self, what: &str) {
        let at = self.now.strftime("%a %Y-%m-%d %H:%M:%S %Q");
        self.history.push(format!("{at} {what}"));
        let too_many = self.history.len().saturating_sub(HISTORY);
        self.history.drain(..too_many);
    }

    fn problem(&mut self, what: &str) {
        let Owner { seed, alarms, .. } = self.owner;
        let history = self.history.join("\n    ");
        let example = format!("  owner {seed}, alarms {alarms:?}\n    {history}");
        self.totals.problem(what, example);
    }
}

/// What comes in that time if every alarm is on time.
fn two_days(mut life: Outcome, now: &Zoned) -> Vec<String> {
    let end = now.timestamp() + SignedDuration::from_hours(48);
    let mut came = Vec::new();
    while let Some(wake) = life.next_wake.filter(|wake| *wake < end) {
        let now = wake.to_zoned(now.time_zone().clone());
        life = handle(life.state, &now, Event::AlarmFired);
        came.extend(life.pushes.iter().map(|push| {
            // An additional one gives those after it others.
            format!("{now} {} {:?}", without_wording(push), push.useful_for)
        }));
    }
    came
}

fn screen_json(state: &State, now: &Zoned) -> Value {
    serde_json::to_value(screen(state, now)).unwrap()
}

/// What it says and opens, whichever of its wordings it has.
fn without_wording(push: &Push) -> String {
    format!("{} opens {:?} note {:?}", name(push), push.opens, push.note)
}

// What follows knows the names from before Milestones 11, 12 and 13 as well, so that
// `npm run simulate` can compare with them. Once Milestone 13 is online, only the new ones are
// needed.

/// "Não estou bem", of which the version before Milestone 12 stored each day. Later ones take it as
/// a use of the app.
const UNWELL: &str = "rest";
/// "Tô indo", of which the version before Milestone 13 stored that of the last day. Later ones take
/// it as a use of the app.
const SET_OFF: &str = "set_off";
/// "Algo menor", of which the same is true.
const SHRINK: &str = "shrink";

fn name(push: &Push) -> String {
    let name = serde_json::to_value(push.message).unwrap();
    names_now(name.as_str().unwrap())
}

fn names_now(names: &str) -> String {
    names.replace("nudge_after_meeting", "nudge_after_later")
}

fn situation_now(situation: &str) -> String {
    let situation = situation.replace("InMeeting", "Later");
    // Before finishing a Workout was the check-in.
    situation.replace("Started", "Moved")
}

fn later() -> Value {
    let is_known = serde_json::from_value::<Action>(json!("later")).is_ok();
    json!(if is_known { "later" } else { "in_meeting" })
}

fn later_on(screen: &Value) -> &Value {
    screen.get("later").unwrap_or(&screen["meeting"])
}

/// Whether two days a week wait for an answer on this screen.
fn proposes_two_days(screen: &Value) -> bool {
    screen["proposal"] == "two_days" || screen["proposes_two_days"] == true
}

/// Lines of `kind` that only one of the two versions has.
fn compare(owner: &Owner, old: &[(String, String)], new: &Record, totals: &mut Totals) {
    let set = |record: &[(String, String)]| record.iter().cloned().collect::<BTreeSet<_>>();
    let (old, new) = (set(old), set(new));
    totals.count("owners compared");
    let who = match (owner.was_unwell, owner.sets_off) {
        _ if owner.trains => ", of who did Workouts",
        (_, true) => ", of who had set off",
        (true, _) => ", of who was unwell",
        _ => "",
    };
    for (which, one, other) in [("only before", &old, &new), ("only now", &new, &old)] {
        for (kind, line) in one.difference(other) {
            totals.problem(
                &format!("{kind}, {which}{who}"),
                format!("  owner {}: {line}", owner.seed),
            );
        }
    }
}

/// What `record` wrote, by owner.
type Recorded = BTreeMap<u64, (Handover, Record)>;

fn write(recorded: Recorded) -> String {
    let owners = recorded.into_iter().map(|(seed, (from, record))| {
        let lines = &record[from.lines..];
        json!({ "seed": seed, "state": from.state, "wake": from.wake, "record": lines }).to_string()
    });
    owners.collect::<Vec<_>>().join("\n")
}

fn read(path: &str) -> Recorded {
    let text = fs::read_to_string(path).expect("the record of the other version");
    let owners = text.lines().map(|line| {
        let mut owner: Value = serde_json::from_str(line).unwrap();
        let from = Handover {
            state: owner["state"].as_str().unwrap().to_owned(),
            wake: serde_json::from_value(owner["wake"].take()).unwrap(),
            lines: 0,
        };
        let record = serde_json::from_value(owner["record"].take()).unwrap();
        (owner["seed"].as_u64().unwrap(), (from, record))
    });
    owners.collect()
}

fn show(problems: &BTreeMap<String, (usize, Vec<String>)>) {
    for (what, (count, examples)) in problems {
        println!("\n{what}: {count}");
        for example in examples {
            println!("{example}");
        }
    }
}

/// `simulate <owners>`, then `record <file>` or `against <file>`, or `only <owner>`.
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let owners: u64 = arguments.first().map_or(300, |it| it.parse().unwrap());
    let option = |name: &str| {
        let at = arguments.iter().position(|it| it == name)?;
        Some(arguments[at + 1].as_str())
    };
    let is_recording = option("record").is_some();
    let old = option("against").map(read).unwrap_or_default();
    let only: Option<u64> = option("only").map(|it| it.parse().unwrap());

    let threads = thread::available_parallelism().map_or(1, |it| it.get() as u64);
    let live = |thread: u64| {
        let (mut totals, mut differences) = (Totals::default(), Totals::default());
        let mut recorded = Recorded::new();
        let seeds = (1..=owners).filter(|seed| seed % threads == thread);
        for seed in seeds.filter(|seed| only.is_none_or(|only| only == *seed)) {
            let owner = Owner::new(seed);
            let is_comparable = !owner.sets && !owner.goes_away && owner.alarms == Alarms::OnTime;
            if is_recording && !is_comparable {
                continue;
            }
            totals.count("owners");
            let (record, handover) = Life::live(&owner, None, &mut totals);
            if !is_comparable {
                continue;
            }
            if is_recording {
                recorded.insert(seed, (handover, record));
            } else if let Some((from, before)) = old.get(&seed) {
                let (now, _) = Life::live(&owner, Some(from.clone()), &mut totals);
                compare(&owner, before, &now, &mut differences);
            }
        }
        (totals, differences, recorded)
    };
    let results: Vec<_> = thread::scope(|scope| {
        let live = &live;
        let threads = (0..threads).map(|thread| scope.spawn(move || live(thread)));
        let threads: Vec<_> = threads.collect();
        threads.into_iter().map(|it| it.join().unwrap()).collect()
    });

    let (mut totals, mut differences) = (Totals::default(), Totals::default());
    let mut recorded = Recorded::new();
    for (its_totals, its_differences, its_recorded) in results {
        totals.add(its_totals);
        differences.add(its_differences);
        recorded.extend(its_recorded);
    }
    if let Some(path) = option("record") {
        fs::write(path, write(recorded)).unwrap();
        return ExitCode::SUCCESS;
    }
    for (what, count) in &totals.counts {
        println!("{what}: {count}");
    }
    show(&totals.problems);
    if !old.is_empty() {
        let compared = differences.counts["owners compared"];
        println!("\n== Compared with the other version: {compared} owners");
        show(&differences.problems);
        if differences.problems.is_empty() {
            println!("Nothing differs.");
        }
    }
    if totals.problems.is_empty() {
        println!("\nAll of it holds.");
        ExitCode::SUCCESS
    } else {
        println!("\nSomething above must not happen.");
        ExitCode::FAILURE
    }
}
