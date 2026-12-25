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
    Action, Event, Outcome, Push, State, SubscriptionFingerprint, day_of, handle, screen,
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
const WATER: [(&str, Time, Time); 3] = [
    ("water_midday", time(13, 0, 0, 0), time(17, 0, 0, 0)),
    ("water_afternoon", time(17, 0, 0, 0), time(21, 0, 0, 0)),
    ("water_evening", time(21, 0, 0, 0), time(22, 0, 0, 0)),
];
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
const THEMES: usize = 8;
const FORTNIGHT_DAYS: i32 = 14;
/// How many examples of each problem are shown.
const EXAMPLES: usize = 2;
/// How much of what happened before a problem is shown.
const HISTORY: usize = 16;
/// The kinds of lines in a record that must never differ, because the owner is measuring with
/// them whether pushes arrive.
const NEVER_DIFFERENT: [&str; 2] = ["test_push", "test_log"];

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
        let a_day = [3, 8, 20][dice.below(3) as usize];
        let mut zone = zone(ZONES[0]);
        let first = Date::constant(2026, 1 + dice.below(12) as i8, 1 + dice.below(28) as i8);
        let mut now = at(first, time(8, 0, 0, 0), &zone);
        let end = now.timestamp() + SignedDuration::from_hours(24 * (20 + dice.below(25) as i64));
        let mut steps = Vec::new();
        while now.timestamp() < end {
            let doing = Doing::draw(&mut dice, day_of(&now), steps.len() as u64);
            steps.push(Step {
                at: now.clone(),
                doing,
            });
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

    fn event(&self, screen: &Value) -> Event {
        // An older version knows some only as a use of the app.
        let event = |action| {
            serde_json::from_value::<Action>(action).map_or(Event::AppOpened, Event::Owner)
        };
        match self {
            Self::Action(action) => event(action.clone()),
            Self::Theme { action, field } => event(json!({ *action: screen[field] })),
            Self::Opened => Event::AppOpened,
            Self::Phone(it) => Event::PhoneSaved(SubscriptionFingerprint(*it)),
            Self::PhoneGone(it) => Event::PhoneGone(SubscriptionFingerprint(*it)),
        }
    }

    fn is_use(&self) -> bool {
        matches!(self, Self::Action(_) | Self::Opened | Self::Theme { .. })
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

/// How many wordings each message has below one of the owner's notes and without, and which of
/// those had their turn.
struct Wordings {
    push: Value,
    /// By the name in the locale file, and whether it is about the words below a note.
    had: BTreeMap<(String, bool), BTreeSet<u64>>,
}

impl Wordings {
    fn new() -> Self {
        let mut locale: Value = serde_json::from_str(LOCALE).unwrap();
        Self {
            push: locale["push"].take(),
            had: BTreeMap::new(),
        }
    }

    /// Whether there are such words, and whether all others had their turn if these had theirs.
    fn take(&mut self, message: &str, wording: u64, has_note: bool) -> bool {
        let own = &self.push[message];
        let shares = has_note && !own.to_string().contains("body_with_note");
        let name = if shares { "with_note" } else { message };
        let wordings = self.push[name].as_object().unwrap();
        let numbered = wordings.keys().filter(|key| key.starts_with("wording_"));
        let count = numbered.count().max(1);
        let had = self.had.entry((name.to_owned(), has_note)).or_default();
        if had.len() == count {
            had.clear();
        }
        (1..=count as u64).contains(&wording) && had.insert(wording)
    }
}

/// What the owner knows of the Themes since their first day, by fortnights from then on.
struct Themes {
    first_day: Date,
    /// Which one was offered, and on which day.
    offered: BTreeMap<i32, (Date, Value)>,
    /// What the owner said to it: whether they go by it.
    answered: BTreeMap<i32, bool>,
}

impl Themes {
    fn fortnight(&self, day: Date) -> i32 {
        (day - self.first_day).get_days().div_euclid(FORTNIGHT_DAYS)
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
                    let latest = self.offered.values().rev().take(THEMES - 1);
                    if latest.into_iter().any(|(_, it)| it == offer) {
                        return Some("a Theme that comes again before the others");
                    }
                    self.offered.insert(now, (today, offer.clone()));
                }
            }
        }
        let is_accepted = self.answered.get(&now) == Some(&true);
        let expected = self.offered.get(&now).filter(|_| is_accepted);
        let expected = expected.map_or(&Value::Null, |(_, theme)| theme);
        (theme != expected).then_some("a Theme that nobody accepted, or an accepted one missing")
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
    /// Days that something other than an alarm happened on, or that travelling touched.
    eventful: BTreeSet<Date>,
    /// The bottles and the answer about meals, as the owner knows them.
    bottles: BTreeMap<Date, u64>,
    ate: BTreeSet<Date>,
    wordings: Wordings,
    /// `None` if another version may have begun with them.
    themes: Option<Themes>,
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
            answered: BTreeMap::new(),
        });
        let mut life = Self {
            owner,
            state,
            wake: from.and_then(|from| from.wake),
            now: start.clone(),
            used: day_of(start),
            last_nudge: None,
            came: BTreeMap::new(),
            eventful: BTreeSet::new(),
            bottles: BTreeMap::new(),
            ate: BTreeSet::new(),
            wordings: Wordings::new(),
            themes,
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
            self.now = fires.to_zoned(self.now.time_zone().clone());
            self.alarm();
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
        self.look_at_themes(false);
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
        let before = serde_json::to_value(screen(&self.state, &self.now)).unwrap();
        if let (Doing::Theme { action, field }, Some(themes)) = (&step.doing, &mut self.themes) {
            themes.learn(today, action, !before[field].is_null());
        }
        let pushes = self.handle(step.doing.event(&before));
        self.look_at_themes(step.doing.is_use());
        if pushes.len() != usize::from(step.doing.asks_for_test()) {
            self.problem("a push at once that nobody asked for");
        }
        let screen = screen(&self.state, &self.now);
        let situation = format!("{} {:?}", self.now, screen.situation(&self.now));
        self.record.push(("situation".to_owned(), situation));
    }

    fn look_at_themes(&mut self, is_use: bool) {
        let screen = serde_json::to_value(screen(&self.state, &self.now)).unwrap();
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
                // Versions may word a push differently, but never one of a test week.
                let mut without_wording = serde_json::to_value(push).unwrap();
                let wording = without_wording.as_object_mut().unwrap().remove("wording");
                json = without_wording.to_string();
                let wording = wording.map_or(1, |it| it.as_u64().unwrap());
                if !self.wordings.take(&kind, wording, push.note.is_some()) {
                    self.problem("a wording that comes again before the others");
                }
            }
            let line = format!("{} {json} {:?}", self.now, push.useful_for);
            self.record.push((kind, line));
        }
        pushes
    }

    /// What must hold for every push that comes by itself, apart from those of a test week.
    fn check(&mut self, push: &Push) {
        let name = name(push);
        let now = self.now.timestamp();
        let today = day_of(&self.now);
        let time = self.now.time();
        let screen = serde_json::to_value(screen(&self.state, &self.now)).unwrap();
        let is_nudge = name.starts_with("nudge");
        let is_for_movement = is_nudge || name == "question" || name == "comeback";

        let ends = now + SignedDuration::try_from(push.useful_for).unwrap();
        let day_ends = self.now.date().tomorrow().unwrap();
        let day_ends = at(day_ends, Time::midnight(), self.now.time_zone()).timestamp();
        if time < Time::constant(10, 30, 0, 0) || ends > day_ends {
            self.problem("a push in the silent hours");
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
            if time < Time::constant(22, 0, 0, 0) {
                self.problem("the Meal Question before its time");
            }
            if self.ate.contains(&today) {
                self.problem("the Meal Question after an answer");
            }
        }
        if let Some((_, from, until)) = WATER.into_iter().find(|(it, ..)| *it == name) {
            let day = self.now.date();
            let until_at = at(day, until, self.now.time_zone()).timestamp();
            if time < from || time >= until || ends > until_at {
                self.problem("water outside its part of the day");
            }
            let needed = if name == "water_evening" { 2 } else { 1 };
            if self.bottles.get(&today).is_some_and(|it| *it >= needed) {
                self.problem("water without being behind");
            }
        }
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
        let logs = serde_json::to_value(screen(&self.state, &self.now)).unwrap();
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
            // Around the lunch slot, the one at midday gives way.
            let has_water = ["water_afternoon", "water_evening"]
                .iter()
                .all(|it| came.iter().any(|came| came == it));
            let has_meals = count(|it| it == "meals") == 1;
            let has_movement = matches!((asked, nudges), (0, 0) | (1, 4));
            if !(has_water && has_meals && has_movement) {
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

fn name(push: &Push) -> String {
    let name = serde_json::to_value(push.message).unwrap();
    name.as_str().unwrap().to_owned()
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
            if owner.alarms != Alarms::OnTime {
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
