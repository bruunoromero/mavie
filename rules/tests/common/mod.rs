//! Lets tests read like days in the owner's life.

// Each test file compiles its own copy and uses only part of it.
#![allow(dead_code)]

use jiff::{Timestamp, ToSpan, Zoned, civil::Time};
use mavie_rules::{
    Action, Answer, DayKind, Event, FuelDraft, FuelId, MealAnswer, Message, MovementPlace,
    MovementSlot, Outcome, Push, Screen, Setting, Situation, State, Theme, handle, screen,
};

pub const SAO_PAULO: &str = "America/Sao_Paulo";

/// Says what a day is, such as `2026-12-24`.
pub fn set_day(day: &str, kind: DayKind) -> Action {
    let day = day.parse().unwrap();
    Action::SetDay { day, kind }
}

pub fn answer(answer: Answer) -> Action {
    Action::Answer(answer)
}

pub fn pick(slot: MovementSlot) -> Action {
    answer(Answer::Slot(slot))
}

/// Writes a new Fuel note.
pub fn write_fuel(id: u64, text: &str) -> Action {
    let mut draft = FuelDraft::new(FuelId(id));
    draft.text = text.to_owned();
    Action::WriteFuel(draft)
}

pub fn mark(id: FuelId, strong: bool) -> Action {
    Action::MarkFuel { id, strong }
}

/// Says how the owner ate on a day, such as `2026-12-24`.
pub fn ate(day: &str, answer: MealAnswer) -> Action {
    let day = day.parse().unwrap();
    Action::AnswerMeals { day, answer }
}

/// A time of day, such as `11:00`.
pub fn clock(at: &str) -> Time {
    at.parse().unwrap()
}

/// Moves a slot of every day to a time such as `11:00`.
pub fn move_slot(slot: MovementSlot, at: &str) -> Action {
    let at = clock(at);
    Action::Set(Setting::SlotTime { slot, at })
}

/// Every choice of places that the owner can make: each has at least one.
pub fn all_choices() -> Vec<Vec<MovementPlace>> {
    let choice = |bits: u32| {
        let places = (0..).zip(MovementPlace::ALL);
        let ticked = places.filter(|(place, _)| bits & (1 << place) != 0);
        ticked.map(|(_, place)| place).collect()
    };
    (1..16).map(choice).collect()
}

/// The Themes that are offered, in order, and the places of which one must be ticked for each.
const THEMES: [(Theme, &[MovementPlace]); 7] = {
    use MovementPlace::{Gym, Home, Outside, Treadmill};
    [
        (Theme::NewPlaylist, &MovementPlace::ALL),
        (Theme::SavedEpisode, &[Treadmill]),
        (Theme::OldFavorite, &[Gym]),
        (Theme::BackAndForth, &MovementPlace::ALL),
        (Theme::SurpriseMachine, &[Gym]),
        (Theme::WalkWithStory, &[Treadmill, Outside]),
        (Theme::DanceFloor, &[Home]),
    ]
};

/// The Themes that can be offered at these places, in order.
pub fn themes_at(choice: &[MovementPlace]) -> Vec<Theme> {
    let fits = |places: &[MovementPlace]| places.iter().any(|place| choice.contains(place));
    let fitting = THEMES.iter().filter(|(_, places)| fits(places));
    fitting.map(|(theme, _)| *theme).collect()
}

/// Mavie after the owner made that choice on 2026-12-25 at 09:00.
pub fn moving_at(choice: &[MovementPlace]) -> Mavie {
    let mut mavie = Mavie::new();
    mavie.choose_places("2026-12-25 09:00", choice);
    mavie
}

/// Whether it is about another habit than Movement. Tests about Movement leave those out.
pub fn is_about_another_habit(push: &Push) -> bool {
    push.message == Message::Meals || is_about_water(push)
}

pub fn is_about_water(push: &Push) -> bool {
    use Message::{WaterAfternoon, WaterEvening, WaterMidday};
    matches!(push.message, WaterMidday | WaterAfternoon | WaterEvening)
}

/// A first day with Mavie from 09:00 on, on which each of these happens and every alarm is on
/// time. Tells what is sent until noon of the day after, with the time of `day`, or the whole
/// one if it is on the next.
pub fn sent_on(day: &str, steps: &[(&str, Action)]) -> Vec<(String, Push)> {
    let mut mavie = Mavie::new();
    let mut last = mavie.event(&format!("{day} 09:00"), Event::AppOpened);
    let mut sent = Vec::new();
    for (at, action) in steps {
        let at = format!("{day} {at}");
        // An alarm of the same minute comes after it.
        let before = mavie.now(&at) - 1.second();
        let before = before.strftime("%Y-%m-%d %H:%M:%S").to_string();
        sent.extend(mavie.alarms_until(&before, last.next_wake));
        last = mavie.owner(&at, action.clone());
        assert!(last.pushes.is_empty(), "nothing is sent at once");
    }
    let noon = mavie.now(&format!("{day} 12:00")) + 1.day();
    let noon = noon.strftime("%Y-%m-%d %H:%M").to_string();
    sent.extend(mavie.alarms_until(&noon, last.next_wake));
    for (at, _) in &mut sent {
        if let Some(time) = at.strip_prefix(day) {
            *at = time.trim().to_owned();
        }
    }
    sent
}

/// Mavie with these notes since the morning of 2026-12-24, of which the ids in `strong` are
/// strong. The first note has the id 1.
pub fn with_notes(texts: &[&str], strong: &[u64]) -> Mavie {
    let mut mavie = Mavie::new();
    for (id, text) in (1..).zip(texts) {
        mavie.owner("2026-12-24 08:00", write_fuel(id, text));
    }
    for id in strong {
        mavie.owner("2026-12-24 08:00", mark(FuelId(*id), true));
    }
    mavie
}

/// Mavie as the owner lives with it. Between events the state is stored and read
/// back, as if the backend restarted every time.
#[derive(Clone)]
pub struct Mavie {
    stored: String,
    time_zone: &'static str,
}

impl Mavie {
    pub fn new() -> Self {
        Self::stored(&serde_json::to_string(&State::default()).unwrap())
    }

    /// Mavie with what an earlier version stored.
    pub fn stored(state: &str) -> Self {
        Self {
            stored: state.to_owned(),
            time_zone: SAO_PAULO,
        }
    }

    pub fn travel_to(&mut self, time_zone: &'static str) {
        self.time_zone = time_zone;
    }

    /// The owner does something at a local time such as `2026-12-24 11:00`.
    pub fn owner(&mut self, local_time: &str, action: Action) -> Outcome {
        self.event(local_time, Event::Owner(action))
    }

    /// The owner ticks these places and no others, which sends nothing.
    pub fn choose_places(&mut self, local_time: &str, choice: &[MovementPlace]) -> Outcome {
        // The first ones to go must not be the last ones.
        let mut places = MovementPlace::ALL;
        places.sort_by_key(|place| !choice.contains(place));
        let mut last = None;
        for place in places {
            let is_on = choice.contains(&place);
            let set = Action::Set(Setting::MovementPlace { place, is_on });
            let outcome = self.owner(local_time, set);
            assert_eq!(outcome.pushes, []);
            last = Some(outcome);
        }
        let ticked = self.screen(local_time).settings.movement_places;
        let is_right = |place: MovementPlace| ticked.has(place) == choice.contains(&place);
        assert!(MovementPlace::ALL.into_iter().all(is_right));
        last.unwrap()
    }

    pub fn event(&mut self, local_time: &str, event: Event) -> Outcome {
        let outcome = handle(self.state(), &self.now(local_time), event);
        self.stored = serde_json::to_string(&outcome.state).unwrap();
        outcome
    }

    /// Lets every alarm from `wake` on fire on time, for as long as they come by then, and tells
    /// what was sent when.
    pub fn alarms_until(
        &mut self,
        local_time: &str,
        mut wake: Option<Timestamp>,
    ) -> Vec<(String, Push)> {
        let last = self.now(local_time).timestamp();
        let mut sent = Vec::new();
        while let Some(at) = wake.filter(|at| *at <= last) {
            let at = self.local(Some(at));
            let outcome = self.event(&at, Event::AlarmFired);
            wake = outcome.next_wake;
            sent.extend(outcome.pushes.into_iter().map(|push| (at.clone(), push)));
        }
        sent
    }

    /// The nudges from an event until the end of its day at midnight, if every alarm is on time.
    pub fn nudges_of(&mut self, day: &str, after: Outcome) -> Vec<(String, Message)> {
        assert!(after.pushes.is_empty(), "nothing is sent at once");
        let sent = self.alarms_until(&format!("{day} 23:59"), after.next_wake);
        let nudges = sent.into_iter().filter_map(|(at, push)| {
            let at = at.strip_prefix(day)?.trim().to_owned();
            let is_nudge = !matches!(
                push.message,
                Message::Question | Message::Comeback | Message::Weekly
            ) && !is_about_another_habit(&push);
            is_nudge.then_some((at, push.message))
        });
        nudges.collect()
    }

    /// A wake time by the phone's clock, such as `2026-12-24 11:00`.
    pub fn local(&self, wake: Option<Timestamp>) -> String {
        let zone = self.now("2026-12-24 12:00").time_zone().clone();
        let at = wake.unwrap().to_zoned(zone);
        at.strftime("%Y-%m-%d %H:%M").to_string()
    }

    /// Lets the alarms of other pushes fire until the next one is a test push's, and
    /// tells when that is. `None` if no test runs any more.
    pub fn next_test_push(&mut self, mut wake: Option<Timestamp>) -> Option<Zoned> {
        let time_zone = self.now("2026-12-24 12:00").time_zone().clone();
        loop {
            let at = wake?.to_zoned(time_zone.clone());
            let local_time = at.datetime().to_string();
            self.screen(&local_time).test_week_ends?;
            let before = self.stored.clone();
            let outcome = self.event(&local_time, Event::AlarmFired);
            if outcome.pushes.iter().any(|push| push.test_push.is_some()) {
                self.stored = before;
                return Some(at);
            }
            wake = outcome.next_wake;
        }
    }

    pub fn screen(&self, local_time: &str) -> Screen {
        screen(&self.state(), &self.now(local_time))
    }

    /// What the app shows at that time.
    pub fn situation(&self, local_time: &str) -> Situation {
        self.screen(local_time).situation(&self.now(local_time))
    }

    fn state(&self) -> State {
        serde_json::from_str(&self.stored).unwrap()
    }

    pub fn now(&self, local_time: &str) -> Zoned {
        format!("{local_time}[{}]", self.time_zone).parse().unwrap()
    }
}
