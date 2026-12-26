//! Lets made-up owners live with Mavie for weeks and checks what must hold on every day,
//! however events, alarms, meetings and travel fall together. What a push says and when is up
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
/// Half of what owners do is close to these, because pushes, slots and meetings meet there.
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
/// How many alarms in a row may fire at the same moment. More would never end.
const MOST_AT_ONCE: usize = 5;
/// An older one can have only one wording for each message.
const LOCALE: &str = include_str!("../../frontend/locales/pt-BR.json");
/// Where a screen has the Theme that waits for an answer, and the accepted one.
const OFFERED_THEME: &str = "offered_theme";
const THEME: &str = "theme";
/// Those that are offered, and the places of which one must be ticked for it.
const THEMES: [(&str, &[&str]); 7] = [
    ("new_playlist", &PLACES),
    ("saved_episode", &["treadmill"]),
    ("old_favorite", &["gym"]),
    ("back_and_forth", &PLACES),
    ("surprise_machine", &["gym"]),
    ("walk_with_story", &["treadmill", "outside"]),
    ("dance_floor", &["home"]),
];
/// One more, which only older versions offer.
const RETIRED_THEME: &str = "character_workout";
const FORTNIGHT_DAYS: i32 = 14;
/// Where the owner can move, and where they do until they say something else.
const PLACES: [&str; 4] = ["gym", "treadmill", "home", "outside"];
const USUAL_PLACES: [&str; 3] = ["gym", "treadmill", "home"];
/// What they can do there instead of the way there. An older version knows only the first two.
const TINY_VERSIONS: [(&str, &str); 4] = [
    ("treadmill_episode", "treadmill"),
    ("at_home", "home"),
    ("walk_outside", "outside"),
    ("at_gym", "gym"),
];
const MOST_TINY_VERSIONS: usize = 3;
/// What in the words of a push names a place or what is done there, and the places of which one
/// must be ticked then.
const NAMES_A_PLACE: [(&str, &[&str]); 12] = [
    ("academia", &["gym"]),
    ("aparelho", &["gym"]),
    ("esteira", &["treadmill"]),
    ("episódio", &["treadmill"]),
    // Both are offered.
    ("episódio ou 10 minutos", &["home", "outside"]),
    ("em casa", &["home"]),
    ("aqui mesmo", &["home"]),
    ("na rua", &["outside"]),
    ("lá fora", &["outside"]),
    ("quarteirão", &["outside"]),
    ("sair e andar", &["outside"]),
    ("a porta e andar", &["outside"]),
];
/// Whether a screen asks what got boring, and the Themes it has to choose from then.
const BOREDOM: &str = "asks_what_got_boring";
const CHOICES: &str = "themes_to_choose";
const UNANSWERED_DAYS: usize = 4;
/// What the owner can say or change without a word about Movement.
const NOT_ABOUT_MOVEMENT: [&str; 12] = [
    "add_bottle",
    "undo_bottle",
    "answer_meals",
    "write_fuel",
    "send_test",
    "start_test_week",
    "stop_test_week",
    "water_target",
    "bottle_ml",
    "water_time",
    "meals_at",
    "silent",
];
/// What is no response before the first Nudge of a day.
const ABOUT_ASKING: [&str; 5] = [
    "\"slot\"",
    "set_anime",
    "_theme",
    "answer_boredom",
    "\"set\"",
];
/// The settings that are times, which owners can put back.
const TIMES: [&str; 6] = [
    "slot_time",
    "first_nudge",
    "water_time",
    "meals_at",
    "silent_from",
    "silent_until",
];
/// Where a screen says that two days a week wait for an answer.
const PROPOSES_TWO: &str = "proposes_two_days";
const REVIEWED_WEEKS: usize = 4;
const MOST_DAYS_PROPOSING: usize = 3;
/// After how many alarms it is tried out what setting a time would do then, and how many times.
const TRIES_PERCENT: u64 = 2;
const TRIES: usize = 4;
/// How many examples of each problem are shown.
const EXAMPLES: usize = 2;
/// How much of what happened before a problem is shown.
const HISTORY: usize = 16;
/// The kinds of lines in a record that must never differ, because the owner is measuring with
/// them whether pushes arrive.
const NEVER_DIFFERENT: [&str; 2] = ["test_push", "test_log"];

/// What a version without places offered. Where the [`Screen`] says it itself, that goes first.
trait BeforePlaces {
    #[allow(dead_code, reason = "only an older version needs it")]
    fn tiny_versions(&self) -> [&'static str; 2] {
        ["treadmill_episode", "at_home"]
    }
}

impl BeforePlaces for Screen {}

/// The places that are ticked on a screen, or those that an older version goes by.
fn places(screen: &Value) -> Vec<&'static str> {
    match screen["settings"].get("movement_places") {
        Some(set) => PLACES.into_iter().filter(|it| set[it] == true).collect(),
        None => USUAL_PLACES.to_vec(),
    }
}

fn has_any(places: &[&str], needed: &[&str]) -> bool {
    needed.iter().any(|place| places.contains(place))
}

fn theme_fits(theme: &Value, places: &[&str]) -> bool {
    let known = THEMES.iter().find(|(name, _)| theme == name);
    known.is_none_or(|(_, needed)| has_any(places, needed))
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
    /// This, with whichever Theme is in that field of the screen. It is only a use of the app if
    /// there is none.
    Theme {
        action: &'static str,
        field: &'static str,
    },
    /// This answer to what got boring, or one of the Themes there. It changes nothing if Mavie
    /// didn't ask.
    Bored(Value),
    BoredOfActivity,
    /// A target of so many days a week, if two wait for an answer. Otherwise it is only a use of
    /// the app.
    AnswerTwoDays(u64),
    /// The last time that the owner set, as it was before.
    SetBack,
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
        // They have a phone, use the app all the same, and hardly ever say a word about Movement.
        let ignores = dice.percent(30);
        // Some stay for months, for what needs that. They rest and do less, or few of their weeks
        // would count for the Target Review.
        let stays = dice.percent(20);
        let a_day = if stays {
            [3, 6][dice.below(2) as usize]
        } else {
            [3, 8, 20][dice.below(3) as usize]
        };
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
        if sets && dice.percent(60) {
            steps.extend(choose_places(&mut dice).map(|doing| Step {
                at: now.clone(),
                doing,
            }));
        }
        let begins_after = steps.len();
        while now.timestamp() < end {
            let doing = if ignores && steps.len() == begins_after {
                Doing::Phone(0)
            } else if sets && dice.percent(15) {
                Doing::Action(json!({ "set": setting(&mut dice) }))
            } else if ignores && dice.percent(95) {
                Doing::draw_without_movement(&mut dice, day_of(&now))
            } else if stays && dice.percent(15) {
                Doing::AnswerTwoDays(2 + dice.below(2))
            } else {
                match Doing::draw(&mut dice, day_of(&now), steps.len() as u64) {
                    Doing::Action(it) if stays && it == "rest" && dice.percent(80) => Doing::Opened,
                    // Also one that isn't offered, as from an old screen.
                    Doing::Action(it) if sets && it.get("shrink_to").is_some() => {
                        let (tiny, _) = TINY_VERSIONS[dice.below(4) as usize];
                        Doing::Action(json!({ "shrink_to": tiny }))
                    }
                    doing => doing,
                }
            };
            let opens = matches!(doing, Doing::Opened);
            let sets_time = doing.sets_time();
            steps.push(Step {
                at: now.clone(),
                doing,
            });
            if opens && dice.percent(50) {
                steps.push(Step {
                    at: &now + 30.seconds(),
                    doing: Doing::draw_answer(&mut dice, sets),
                });
            }
            if sets_time && dice.percent(30) {
                let later = SignedDuration::from_secs(1 + dice.below(15 * 60) as i64);
                now = &now + later;
                steps.push(Step {
                    at: now.clone(),
                    doing: Doing::SetBack,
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
        Self {
            seed,
            alarms,
            steps,
            sets,
            updates_before,
        }
    }

    fn travels(&self) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| step.at.time_zone() != self.steps[0].at.time_zone())
    }

    /// The same life, but only opening the app where they changed a setting.
    fn without_settings(&self) -> Self {
        let steps = self.steps.iter().map(|step| Step {
            at: step.at.clone(),
            doing: match &step.doing {
                it if it.sets() => Doing::Opened,
                it => it.clone(),
            },
        });
        Self {
            steps: steps.collect(),
            ..*self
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

/// Ticks some places and no others, one after the other.
fn choose_places(dice: &mut Dice) -> impl Iterator<Item = Doing> + use<> {
    let choice = 1 + dice.below(15);
    let mut places = (0..4).map(|it| (choice & (1 << it) != 0, PLACES[it]));
    let mut places: [_; 4] = std::array::from_fn(|_| places.next().unwrap());
    // The last one that is on can't be switched off.
    places.sort_by_key(|(is_on, _)| !is_on);
    places.into_iter().map(|(is_on, place)| {
        let place = json!({ "place": place, "is_on": is_on });
        Doing::Action(json!({ "set": { "movement_place": place } }))
    })
}

fn sets_place(action: &Value) -> bool {
    action["set"].get("movement_place").is_some()
}

/// Any setting. Many conflict with the others, and then nothing may change.
fn setting(dice: &mut Dice) -> Value {
    let near = |dice: &mut Dice, hour: i8| {
        let by = 5 * (dice.below(2 * 36 + 1) as i64 - 36);
        time(hour, 0, 0, 0).wrapping_add(by.minutes()).to_string()
    };
    match dice.below(15) {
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
        12..=13 => place(dice),
        _ => json!({ "silent_until": near(dice, 9) }),
    }
}

fn place(dice: &mut Dice) -> Value {
    json!({ "movement_place": { "place": dice.one_of(&PLACES), "is_on": dice.percent(50) } })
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
            31..=34 => json!("rest"),
            35..=38 => json!("take_back_skip"),
            39..=43 => json!("set_off"),
            44..=46 => json!({ "shrink_to": dice.one_of(&["treadmill_episode", "at_home"]) }),
            47..=58 => json!("in_meeting"),
            59..=64 => json!("end_meeting"),
            65..=66 => json!("start_test_week"),
            67 if dice.percent(20) => json!("stop_test_week"),
            67..=69 => {
                let text = format!("nota {number}");
                json!({ "write_fuel": { "id": number, "text": text, "original": "" } })
            }
            70 => json!("send_test"),
            71..=74 => return Self::Phone(dice.below(3)),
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
            92..=94 => {
                let (action, field) = match dice.below(5) {
                    0..=1 => ("accept_theme", OFFERED_THEME),
                    2..=3 => ("decline_theme", OFFERED_THEME),
                    _ => ("end_theme", THEME),
                };
                return Self::Theme { action, field };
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

    /// To what got boring. Only who `sets` things may change what later pushes say.
    fn draw_answer(dice: &mut Dice, sets: bool) -> Self {
        Self::Bored(match dice.below(6) {
            0 => json!("close"),
            1 => json!("times"),
            // Only an older app still says so.
            2 => json!("anime"),
            3 if sets => json!({ "note_in_every_nudge": dice.percent(50) }),
            3 => json!("write_note"),
            _ => return Self::BoredOfActivity,
        })
    }

    fn event(&self, screen: &Value) -> Event {
        // An older version knows some only as a use of the app.
        let event = |action| {
            serde_json::from_value::<Action>(action).map_or(Event::AppOpened, Event::Owner)
        };
        match self {
            Self::Action(action) => event(action.clone()),
            Self::Theme { action, field } => event(json!({ *action: screen[field] })),
            Self::Bored(answer) => event(json!({ "answer_boredom": answer })),
            Self::BoredOfActivity => {
                let theme = &screen[CHOICES][0];
                event(json!({ "answer_boredom": { "theme": theme } }))
            }
            Self::AnswerTwoDays(days) if screen[PROPOSES_TWO] == true => {
                event(json!({ "set": { "movement_target": days } }))
            }
            Self::AnswerTwoDays(_) => Event::AppOpened,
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

    fn asks_for_test(&self) -> bool {
        matches!(self, Self::Action(action) if action == "send_test")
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

/// The words of each message, and when each of its wordings came. Those that messages share with
/// one of the owner's notes take turns of their own.
struct Wordings {
    push: Value,
    /// By the name in the locale file.
    turns: BTreeMap<String, WordingTurns>,
}

#[derive(Default)]
struct WordingTurns {
    count: usize,
    /// The last turn of each wording.
    last: BTreeMap<u64, usize>,
    /// Since which turn each fits the places without a break.
    fits_since: BTreeMap<u64, usize>,
}

impl Wordings {
    fn new() -> Self {
        let mut locale: Value = serde_json::from_str(LOCALE).unwrap();
        Self {
            push: locale["push"].take(),
            turns: BTreeMap::new(),
        }
    }

    /// What is wrong with these words for an owner who moves at these places, if anything.
    fn take(
        &mut self,
        message: &str,
        wording: u64,
        has_note: bool,
        places: &[&str],
    ) -> Option<&'static str> {
        let own = &self.push[message];
        let shares = has_note && !own.to_string().contains("_with_note");
        let name = if shares { "with_note" } else { message };
        let wordings = self.push[name].as_object().unwrap();
        let turns = self.turns.entry(name.to_owned()).or_default();
        turns.count += 1;
        let now = turns.count;
        for (name, words) in wordings {
            // An older version can have only one, without a number.
            let number = name
                .strip_prefix("wording_")
                .map_or(1, |it| it.parse().unwrap());
            let words = words.to_string().to_lowercase();
            let mut named = NAMES_A_PLACE.iter().filter(|(it, _)| words.contains(it));
            if named.all(|(_, needed)| has_any(places, needed)) {
                turns.fits_since.entry(number).or_insert(now);
            } else {
                turns.fits_since.remove(&number);
            }
        }
        if !turns.fits_since.contains_key(&wording) {
            return Some("words about a place that isn't ticked, or no words at all");
        }
        let last = turns.last.insert(wording, now)?;
        let is_left_out = |(it, since): (&u64, &usize)| {
            *since <= last && turns.last.get(it).is_none_or(|turn| *turn < last)
        };
        let is_early = turns.fits_since.iter().any(is_left_out);
        is_early.then_some("a wording that comes again before the others")
    }
}

/// What the owner knows of the Themes since their first day, by fortnights from then on.
struct Themes {
    first_day: Date,
    /// Which one was offered, and on which day.
    offered: BTreeMap<i32, (Date, Value)>,
    /// Those that were offered or chosen since all of them last were, the latest last.
    had: Vec<Value>,
    /// What the owner said to it: whether they go by it.
    answered: BTreeMap<i32, bool>,
}

impl Themes {
    fn fortnight(&self, day: Date) -> i32 {
        (day - self.first_day).get_days().div_euclid(FORTNIGHT_DAYS)
    }

    fn had_all(&self) -> bool {
        let offered = self.had.iter().filter(|it| **it != RETIRED_THEME);
        offered.count() == THEMES.len()
    }

    /// Whether another one that can be done at these places should come first.
    fn is_early(&self, offer: &Value, places: &[&str]) -> bool {
        let turn = |theme: &Value| self.had.iter().position(|had| had == theme);
        let mut others = THEMES.iter().map(|(name, _)| json!(name));
        !self.had_all() && others.any(|it| theme_fits(&it, places) && turn(&it) < turn(offer))
    }

    fn take_turn(&mut self, today: Date, theme: Value) {
        if self.had_all() {
            self.had.clear();
        }
        self.had.retain(|it| *it != theme);
        self.had.push(theme.clone());
        self.offered.insert(self.fortnight(today), (today, theme));
    }

    fn learn(&mut self, today: Date, action: &str, was_there: bool) {
        if was_there {
            let accepts = action == "accept_theme";
            self.answered.insert(self.fortnight(today), accepts);
        }
    }

    /// What must not be on this `screen`, which follows the owner's own doing if `is_use`.
    fn problem_on(&mut self, screen: &Value, today: Date, is_use: bool) -> Option<&'static str> {
        let now = self.fortnight(today);
        let (offer, theme) = (&screen[OFFERED_THEME], &screen[THEME]);
        if !offer.is_null() {
            if self.answered.contains_key(&now) {
                return Some("a Theme offered again after an answer");
            }
            match self.offered.get(&now) {
                Some(known) if *known != (today, offer.clone()) => {
                    return Some("a second Theme, or a second day with one, in a fortnight");
                }
                Some(_) => {}
                None if !is_use => return Some("a Theme that no use of the app brought"),
                None => {
                    let is_early = self.is_early(offer, &places(screen));
                    self.take_turn(today, offer.clone());
                    if is_early {
                        return Some("a Theme that comes again before the others");
                    }
                }
            }
        }
        let is_accepted = self.answered.get(&now) == Some(&true);
        let expected = self.offered.get(&now).filter(|_| is_accepted);
        let expected = expected.map_or(&Value::Null, |(_, theme)| theme);
        (theme != expected).then_some("a Theme that nobody accepted, or an accepted one missing")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NudgedDay {
    Unanswered,
    Answered,
    /// Some push of that day is known not to have arrived.
    Lost,
}

/// What the owner knows of the question what got boring.
struct Boredom {
    phone: Option<u64>,
    /// The last one whose pushes no longer arrive. Giving that again repairs nothing.
    gone: Option<u64>,
    nudged: BTreeMap<Date, NudgedDay>,
    last_nudge: Option<(Timestamp, Date)>,
    asked: Option<Date>,
    is_answered: bool,
}

impl Boredom {
    fn nudge(&mut self, now: &Zoned) {
        let today = day_of(now);
        let first = match self.phone {
            Some(_) => NudgedDay::Unanswered,
            None => NudgedDay::Lost,
        };
        let day = self.nudged.entry(today).or_insert(first);
        if self.phone.is_none() && *day == NudgedDay::Unanswered {
            *day = NudgedDay::Lost;
        }
        self.last_nudge = Some((now.timestamp(), today));
    }

    /// `asked` is whether Mavie was asking right before that.
    fn learn(&mut self, event: &Event, asked: bool, now: &Zoned) {
        let today = day_of(now);
        let action = match event {
            Event::Owner(action) => serde_json::to_string(action).unwrap(),
            Event::AppOpened => String::new(),
            Event::PhoneSaved(SubscriptionFingerprint(phone)) => {
                if self.gone != Some(*phone) {
                    (self.phone, self.gone) = (Some(*phone), None);
                }
                return;
            }
            Event::PhoneGone(SubscriptionFingerprint(phone)) => {
                let is_current = self.phone.is_none_or(|it| it == *phone);
                if is_current && self.gone.is_none() {
                    (self.phone, self.gone) = (None, Some(*phone));
                    if let Some(day) = self.nudged.get_mut(&today) {
                        *day = match *day {
                            NudgedDay::Unanswered => NudgedDay::Lost,
                            known => known,
                        };
                    }
                }
                return;
            }
            _ => return,
        };
        self.is_answered |= asked && action.contains("answer_boredom");
        let has = |words: &[&str]| words.iter().any(|it| action.contains(it));
        let is_word = !action.is_empty() && !has(&NOT_ABOUT_MOVEMENT);
        let tapped = self.last_nudge.filter(|(sent, _)| {
            now.timestamp().duration_since(*sent) <= SignedDuration::from_hours(1)
        });
        let was_nudged = self.last_nudge.is_some_and(|(_, day)| day == today);
        if let Some((_, day)) = tapped {
            self.nudged.insert(day, NudgedDay::Answered);
        } else if is_word && (was_nudged || !has(&ABOUT_ASKING)) {
            // Also on a day without any Nudge, or before the first, which it then covers.
            self.nudged.insert(today, NudgedDay::Answered);
        }
    }

    /// Whether the days before `today` have so many without a response in a row. Of any, or of
    /// the last ones.
    fn has_ignored(&self, today: Date, last: bool) -> bool {
        let from = self.asked.unwrap_or(Date::MIN);
        let days = self.nudged.range(from..today).map(|(_, it)| *it);
        let days: Vec<_> = days.filter(|it| *it != NudgedDay::Lost).collect();
        let mut rows = days.windows(UNANSWERED_DAYS).rev();
        let is_row = |row: &[NudgedDay]| row.iter().all(|it| *it == NudgedDay::Unanswered);
        if last {
            rows.next().is_some_and(is_row)
        } else {
            rows.any(is_row)
        }
    }

    /// What must not be so on this `screen`. `opened` is whether the owner just opened the app.
    fn problem_on(
        &mut self,
        screen: &Value,
        situation: &str,
        opened: bool,
        now: &Zoned,
    ) -> Option<&'static str> {
        let today = day_of(now);
        let is_rested = self
            .asked
            .is_none_or(|last| (today - last).get_days() >= FORTNIGHT_DAYS);
        // The question of the day comes first.
        let is_calm = ["OfficeDay", "Planned", "Started", "Skipped", "HomeDay"]
            .iter()
            .any(|it| situation.starts_with(it))
            && (5..20).contains(&now.hour());
        let has_other = !screen[OFFERED_THEME].is_null() || screen[PROPOSES_TWO] == true;
        if screen[BOREDOM] != true {
            let is_due = is_rested && self.has_ignored(today, true);
            let is_missing = opened && is_calm && is_due;
            return is_missing.then_some("what got boring isn't asked");
        }
        if has_other {
            return Some("two Proposals at a time");
        }
        if self.asked == Some(today) {
            return self
                .is_answered
                .then_some("what got boring, again after an answer");
        }
        if !is_rested {
            return Some("what got boring, again within two weeks");
        }
        if !self.has_ignored(today, false) {
            return Some("what got boring, though the owner responded");
        }
        if !opened || !is_calm {
            return Some("what got boring at a bad moment");
        }
        self.asked = Some(today);
        self.is_answered = false;
        None
    }
}

/// What the owner knows that the Target Review goes by, since their first day.
struct Review {
    first_day: Date,
    moved: BTreeSet<Date>,
    rested: BTreeSet<Date>,
    /// On which they used the app. The first day counts as one.
    used: BTreeSet<Date>,
    /// On which two days a week were proposed.
    proposed: BTreeSet<Date>,
}

impl Review {
    fn new(first_day: Date) -> Self {
        Self {
            first_day,
            moved: BTreeSet::new(),
            rested: BTreeSet::new(),
            used: BTreeSet::from([first_day]),
            proposed: BTreeSet::new(),
        }
    }

    fn learn(&mut self, screen: &Value, today: Date, is_use: bool) {
        let days = [
            (&mut self.moved, screen["checked_in"] == true),
            (&mut self.rested, screen["resting"] == true),
        ];
        for (days, is_one) in days {
            if is_one {
                days.insert(today);
            } else {
                days.remove(&today);
            }
        }
        if is_use {
            self.used.insert(today);
        }
    }

    /// Whether three days a week were too many. `None` until enough weeks went by.
    fn finds_too_much(&self, today: Date) -> Option<bool> {
        let used: Vec<_> = self.used.iter().collect();
        let absent: BTreeSet<Date> = used
            .windows(2)
            .filter(|uses| (*uses[1] - *uses[0]).get_days() >= ABSENT_AFTER_DAYS)
            .flat_map(|uses| {
                let after = uses[0].series(1.day()).skip(1);
                after.take_while(|day| day < uses[1])
            })
            .collect();
        let days: Vec<_> = self.first_day.series(1.day()).take(500).collect();
        let is_monday = |day: &&Date| day.weekday() == jiff::civil::Weekday::Monday;
        let from = days.iter().position(|day| is_monday(&day)).unwrap();
        let weeks = days[from..].chunks_exact(7).filter(|week| week[6] < today);
        let met: Vec<bool> = weeks
            .filter(|week| {
                !week
                    .iter()
                    .any(|day| self.rested.contains(day) || absent.contains(day))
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
        // Travelling can bring back the day before, which gets none.
        let is_latest = self.proposed.last().is_none_or(|last| *last <= today);
        let has_own_target = !screen["settings"]["movement_target"].is_null();
        let has_theme = !screen[OFFERED_THEME].is_null();
        let is_due = |it: &Self| {
            !has_own_target
                && (is_known || it.proposed.len() < MOST_DAYS_PROPOSING)
                && it.finds_too_much(today) == Some(true)
        };
        if screen[PROPOSES_TWO] != true {
            // It was offered before if no use of the app came in between.
            let is_first = is_use && has_theme && is_latest && !is_known;
            return (is_first && is_due(self)).then_some("a Theme before the target");
        }
        if has_theme {
            return Some("two Proposals at a time");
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
    /// What came on each day by itself, apart from a test week.
    came: BTreeMap<Date, Vec<String>>,
    /// What was set on each day that had a push.
    set: BTreeMap<Date, Set>,
    /// Days that something other than an alarm happened on, or that travelling touched.
    eventful: BTreeSet<Date>,
    /// The bottles and the answer about meals, as the owner knows them.
    bottles: BTreeMap<Date, u64>,
    ate: BTreeSet<Date>,
    wordings: Wordings,
    /// What puts back the last time that the owner set.
    set_back: Option<Value>,
    /// `None` if another version may have begun with them.
    themes: Option<Themes>,
    boredom: Option<Boredom>,
    /// The same.
    review: Option<Review>,
    record: Record,
    history: Vec<String>,
    totals: &'a mut Totals,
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
        let themes = from.is_none().then(|| Themes {
            first_day: day_of(start),
            offered: BTreeMap::new(),
            had: Vec::new(),
            answered: BTreeMap::new(),
        });
        let boredom = from.is_none().then_some(Boredom {
            phone: None,
            gone: None,
            nudged: BTreeMap::new(),
            last_nudge: None,
            asked: None,
            is_answered: false,
        });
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
            eventful: BTreeSet::new(),
            bottles: BTreeMap::new(),
            ate: BTreeSet::new(),
            wordings: Wordings::new(),
            set_back: None,
            themes,
            boredom,
            review,
            record: Vec::new(),
            history: Vec::new(),
            totals,
        };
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

    fn alarm(&mut self) {
        self.note("alarm");
        let pushes = self.handle(Event::AlarmFired);
        self.look_at_places();
        self.look_at_themes(false);
        self.look_at_boredom(false);
        self.look_at_review(false);
        let mut others = 0;
        for push in &pushes {
            if push.test_push.is_none() {
                // Only an alarm that is hours late brings the morning's together with another.
                others += usize::from(!MORNING.contains(&name(push).as_str()));
                self.check(push);
            }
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
        if let (Doing::Theme { action, field }, Some(themes)) = (&step.doing, &mut self.themes) {
            themes.learn(today, action, !before[field].is_null());
        }
        let is_asked = before[BOREDOM] == true;
        if let (Doing::BoredOfActivity, true) = (&step.doing, is_asked) {
            self.choose_theme(&before, today);
        }
        let set_back = self.set_back.take();
        let event = match (&step.doing, &set_back) {
            (Doing::SetBack, Some(set)) => Doing::Action(set.clone()).event(&before),
            (doing, _) => doing.event(&before),
        };
        if let Doing::Action(action) = &step.doing {
            self.set_back = putting_back(action, &before);
        }
        if let Some(boredom) = &mut self.boredom {
            boredom.learn(&event, is_asked, &self.now);
        }
        let opens = event == Event::AppOpened;
        if matches!(&step.doing, Doing::Action(action) if sets_place(action)) {
            self.check_place(&event);
        }
        let pushes = self.handle(event);
        self.look_at_boredom(opens);
        self.look_at_places();
        self.look_at_themes(step.doing.is_use());
        if let (Doing::Bored(answer), false) = (&step.doing, is_asked) {
            let after = screen_json(&self.state, &self.now);
            if before["settings"] != after["settings"] {
                self.problem(&format!("{answer} that nobody asked for"));
            }
        }
        self.look_at_review(step.doing.is_use());
        if let Some(before) = before_setting {
            self.check_setting(&before);
        }
        if pushes.len() != usize::from(step.doing.asks_for_test()) {
            self.problem("a push at once that nobody asked for");
        }
        let screen = screen(&self.state, &self.now);
        let situation = format!("{} {:?}", self.now, screen.situation(&self.now));
        self.record.push(("situation".to_owned(), situation));
        let screen = serde_json::to_value(&screen).unwrap();
        let themes = [OFFERED_THEME, THEME, CHOICES].map(|field| &screen[field]);
        let themes = format!("{} {themes:?}", self.now);
        self.record.push(("themes".to_owned(), themes));
    }

    /// What if the owner opened the app now and set a time? Changes nothing.
    fn try_settings(&mut self) {
        let mut dice = Dice::new(self.owner.seed ^ self.now.timestamp().as_second() as u64);
        if !dice.percent(TRIES_PERCENT) {
            return;
        }
        let place = json!({ "set": place(&mut dice) });
        if let Ok(place) = serde_json::from_value(place) {
            self.check_place(&Event::Owner(place));
        }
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

    /// Setting a place changes what pushes say, but not which ones come, or when. Changes nothing.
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
        let is_meals = |push: &String| push.contains("\"meals\"");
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
    fn check_setting(&mut self, opened: &Outcome) {
        let before = &screen_json(&opened.state, &self.now);
        let after = screen_json(&self.state, &self.now);
        let was_flipped = before["days"][0] != after["days"][0];
        if before["comeback"] != after["comeback"] && !was_flipped {
            self.problem("a setting that brings or ends a Comeback");
        }
        let untouched = [
            "checked_in",
            "answer",
            "resting",
            "set_off",
            "tiny",
            "bottles",
            "meal_answer",
            "days_moved",
            "last_celebration",
            "test_logs",
            "test_week_ends",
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

    /// Whatever Mavie offers can be done where the owner moves.
    fn look_at_places(&mut self) {
        let shown = screen(&self.state, &self.now);
        let screen = serde_json::to_value(&shown).unwrap();
        let places = places(&screen);
        if places.is_empty() {
            self.problem("no place left");
        }
        let tiny = serde_json::to_value(shown.tiny_versions()).unwrap();
        let tiny = tiny.as_array().unwrap();
        if tiny.is_empty() || tiny.len() > MOST_TINY_VERSIONS {
            self.problem("no Tiny Version, or too many");
        }
        let is_there = |tiny: &Value| {
            let mut known = TINY_VERSIONS.iter();
            known.any(|(name, place)| tiny == name && places.contains(place))
        };
        if !tiny.iter().all(is_there) {
            self.problem("a Tiny Version at a place that isn't ticked");
        }
        let choices = screen[CHOICES].as_array().into_iter().flatten();
        let mut themes = choices.chain([&screen[OFFERED_THEME]]);
        if themes.any(|theme| !theme_fits(theme, &places)) {
            self.problem("a Theme for a place that isn't ticked");
        }
    }

    fn look_at_themes(&mut self, is_use: bool) {
        let screen = screen_json(&self.state, &self.now);
        let Some(themes) = &mut self.themes else {
            return;
        };
        let offers = themes.offered.len();
        let problem = themes.problem_on(&screen, day_of(&self.now), is_use);
        if themes.offered.len() > offers {
            self.totals.count("Themes offered");
        }
        if let Some(problem) = problem {
            self.problem(problem);
        }
    }

    /// Mavie offers some because the activity got boring, and the owner takes the first.
    fn choose_theme(&mut self, screen: &Value, today: Date) {
        let Some(themes) = &mut self.themes else {
            return;
        };
        let choices = screen[CHOICES].as_array().unwrap();
        let now = themes.fortnight(today);
        let known = themes.offered.get(&now).cloned();
        themes.take_turn(today, choices[0].clone());
        themes.answered.insert(now, true);
        self.totals
            .count("Themes chosen because the activity got boring");
        let is_known = known.is_some_and(|(_, known)| choices.contains(&known));
        if is_known || choices.len() > 3 {
            self.problem("a Theme to choose that the fortnight already had");
        }
    }

    /// Call it before any other Proposal is looked at, so that it knows only the earlier ones.
    fn look_at_boredom(&mut self, opens: bool) {
        let shown = screen(&self.state, &self.now);
        let situation = format!("{:?}", shown.situation(&self.now));
        let screen = serde_json::to_value(&shown).unwrap();
        let today = day_of(&self.now);
        // Also if it has an answer already.
        let mut themes = self.themes.iter().flat_map(|it| it.offered.values());
        let mut reviews = self.review.iter().flat_map(|it| &it.proposed);
        let had_other = themes.any(|(day, _)| *day == today) || reviews.any(|day| *day == today);
        let Some(boredom) = &mut self.boredom else {
            return;
        };
        let asked = boredom.asked;
        let problem = boredom.problem_on(&screen, &situation, opens && !had_other, &self.now);
        if boredom.asked != asked {
            self.totals.count("asked what got boring");
        }
        // Travelling can bring back a day, or skip some of one.
        let is_missing = problem.is_some_and(|it| it.ends_with("isn't asked"));
        if let Some(problem) = problem.filter(|_| !is_missing || !self.owner.travels()) {
            self.problem(problem);
        }
    }

    fn look_at_review(&mut self, is_use: bool) {
        let screen = screen_json(&self.state, &self.now);
        let today = day_of(&self.now);
        let review = self.review.as_mut();
        if let Some(problem) = review.and_then(|it| it.problem_on(&screen, today, is_use)) {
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

    /// Stores the state and reads it back, as the backend does.
    fn handle(&mut self, event: Event) -> Vec<Push> {
        let state = std::mem::take(&mut self.state);
        let Outcome {
            state,
            pushes,
            next_wake,
        } = handle(state, &self.now, event);
        self.state = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        self.wake = next_wake;
        for push in &pushes {
            let kind = match push.test_push {
                Some(_) => "test_push".to_owned(),
                None => name(push),
            };
            self.totals.count(&kind);
            self.note(&format!("  sent {kind}"));
            let mut json = serde_json::to_string(push).unwrap();
            if push.test_push.is_none() {
                // Another wording is a difference of its own, so that one doesn't hide the other.
                let mut without_wording = serde_json::to_value(push).unwrap();
                let wording = without_wording.as_object_mut().unwrap().remove("wording");
                json = without_wording.to_string();
                let wording = wording.map_or(1, |it| it.as_u64().unwrap());
                let places = places(&screen_json(&self.state, &self.now));
                let has_note = push.note.is_some();
                if let Some(problem) = self.wordings.take(&kind, wording, has_note, &places) {
                    self.problem(problem);
                }
                let line = format!("{} {kind} {wording}", self.now);
                self.record.push(("wording".to_owned(), line));
            }
            let line = format!("{} {json} {:?}", self.now, push.useful_for);
            self.record.push((kind.clone(), line));
            if let Some(boredom) = self.boredom.as_mut().filter(|_| kind.starts_with("nudge")) {
                boredom.nudge(&self.now);
            }
        }
        pushes
    }

    /// What must hold for every push that comes by itself, apart from those of a test week.
    fn check(&mut self, push: &Push) {
        let name = name(push);
        let now = self.now.timestamp();
        let today = day_of(&self.now);
        let at = into_day(self.now.time());
        let shown = screen(&self.state, &self.now);
        let screen = serde_json::to_value(&shown).unwrap();
        let set = Set::read(&screen);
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
        if !push.is_declarative() {
            self.problem("a push that isn't declarative");
        }
        if screen["resting"] == true {
            self.problem("a push on a day of Rest");
        }
        let is_absent = (today - self.used).get_days() >= ABSENT_AFTER_DAYS;
        if is_absent != (name == "weekly") {
            self.problem("another push than the Weekly Message in an Absence, or that one outside");
        }
        if is_for_movement && (screen["checked_in"] == true || screen["answer"] == "skip") {
            self.problem("Movement after a check-in or a skip");
        }
        let meeting = &screen["meeting"];
        let back_at = meeting["back_at"].as_str();
        let back_at = back_at.map(|it| it.parse::<Timestamp>().unwrap());
        if meeting["ended"] == false && back_at.is_some_and(|back_at| back_at > now) {
            self.problem("a push in a meeting");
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
        let logs = screen_json(&self.state, &self.now);
        let logs = logs["test_logs"].to_string();
        self.record.push(("test_log".to_owned(), logs));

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
            let last_used = used.iter().filter(|it| **it <= day).max().unwrap_or(&first);
            let is_absent = (day - *last_used).get_days() >= ABSENT_AFTER_DAYS;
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
            let mut json = serde_json::to_value(push).unwrap();
            json.as_object_mut().unwrap().remove("wording");
            format!("{now} {json} {:?}", push.useful_for)
        }));
    }
    came
}

fn screen_json(state: &State, now: &Zoned) -> Value {
    serde_json::to_value(screen(state, now)).unwrap()
}

fn name(push: &Push) -> String {
    let name = serde_json::to_value(push.message).unwrap();
    name.as_str().unwrap().to_owned()
}

/// What the owner measures in a test week.
fn measured(record: &Record) -> Vec<&(String, String)> {
    let lines = record.iter();
    lines
        .filter(|(kind, _)| NEVER_DIFFERENT.contains(&kind.as_str()))
        .collect()
}

/// Lines of `kind` that only one of the two versions has.
fn compare(seed: u64, old: &[(String, String)], new: &Record, totals: &mut Totals) {
    let set = |record: &[(String, String)]| record.iter().cloned().collect::<BTreeSet<_>>();
    let (old, new) = (set(old), set(new));
    totals.count("owners compared");
    for (which, one, other) in [("only before", &old, &new), ("only now", &new, &old)] {
        for (kind, line) in one.difference(other) {
            totals.problem(
                &format!("{kind}, {which}"),
                format!("  owner {seed}: {line}"),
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
            totals.count("owners");
            let (record, handover) = Life::live(&owner, None, &mut totals);
            if owner.sets && owner.alarms == Alarms::OnTime {
                let without = owner.without_settings();
                let (without, _) = Life::live(&without, None, &mut Totals::default());
                if measured(&record) != measured(&without) {
                    let example = format!("  owner {seed}");
                    totals.problem("a test week that goes by a setting", example);
                }
            }
            if owner.sets || owner.alarms != Alarms::OnTime {
                continue;
            }
            if is_recording {
                recorded.insert(seed, (handover, record));
            } else if let Some((from, before)) = old.get(&seed) {
                let (now, _) = Life::live(&owner, Some(from.clone()), &mut totals);
                compare(seed, before, &now, &mut differences);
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
    let is_measured = |what: &String| NEVER_DIFFERENT.iter().any(|it| what.starts_with(it));
    let breaks_test_week = differences.problems.keys().any(is_measured);
    if totals.problems.is_empty() && !breaks_test_week {
        println!("\nAll of it holds.");
        ExitCode::SUCCESS
    } else {
        println!("\nSomething above must not happen.");
        ExitCode::FAILURE
    }
}
