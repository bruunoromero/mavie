//! Every behaviour of Mavie, in plain Rust.
//!
//! [`handle`] is the only way anything changes and [`screen`] is the only way to
//! see the result. This library decides what each push says and when, but knows nothing
//! about sending it, Cloudflare, HTTP or how a screen is drawn (ADR-0002). Time and random
//! choices are always passed in, never read here.

mod absence;
mod anime;
mod boredom;
mod by_day;
mod celebration;
mod chance;
mod clock;
mod comeback;
mod days;
mod fuel;
mod giving_way;
mod in_bloom;
mod launch_sequence;
mod meal_push;
mod meals;
mod meeting;
mod morning_push;
mod moved_slot;
mod movement_place;
mod note_of_day;
mod nudge_notes;
mod nudges;
mod page;
mod proposal;
mod push;
mod push_permission;
mod question;
mod screen;
mod settings;
mod situation;
mod skip;
mod sky;
mod target_review;
mod test_week;
mod theme;
mod tiny_version;
mod turns;
mod water;
mod water_nudges;
mod wordings;

use absence::Absences;
pub use anime::Anime;
use boredom::Boredom;
pub use boredom::BoredomAnswer;
pub use celebration::Celebration;
pub use clock::Silence;
pub use clock::day_of;
use clock::{day_at, next_of, on_day, timestamp};
use comeback::ComebackNotes;
pub use days::{DayKind, HomeWeekdays, PlannedDay, Weekday};
use days::{Days, HomeWeekdaysBefore};
use fuel::Notes;
pub use fuel::{Fuel, FuelDraft, FuelEntry, FuelId, FuelRefusal};
pub use in_bloom::InBloom;
use jiff::{
    Timestamp, Zoned,
    civil::{Date, DateTime},
};
use launch_sequence::SetOff;
use meal_push::MealPush;
use meals::Meals;
pub use meals::{MealAnswer, MealView, WayToMeals};
use meeting::Meeting;
use morning_push::MorningPush;
use moved_slot::SetAside;
pub use movement_place::{MovementPlace, MovementPlaces};
use note_of_day::NotesOfDays;
use nudge_notes::NudgeNotes;
use nudges::Nudges;
pub use page::{FROM_PUSH, Page};
pub use proposal::Proposal;
use proposal::Proposed;
pub use push::{Message, Push};
pub use push_permission::{Permission, PushInvitation, PushRepair, PushTrouble};
use question::Answers;
pub use question::{Answer, MovementSlot};
pub use screen::{BOTTLE_UNDO_OFFERED_FOR, Screen, screen};
use serde::{Deserialize, Serialize};
pub use settings::{Clash, Conflict, Setting, Settings, SlotTimes, WaterTimes};
pub use situation::Situation;
pub use sky::{Mood, Sky, mood, next_moment, sky};
use std::collections::BTreeSet;
use test_week::TestWeeks;
pub use test_week::{Arrival, LoggedPush, Receipt, TestLog};
pub use theme::Theme;
use theme::Themes;
pub use tiny_version::TinyVersion;
pub use water::BottleResponse;
use water::Bottles;
use water_nudges::WaterNudges;
pub use water_nudges::WaterTime;
use wordings::Wordings;

/// One area of healthy living the app helps with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    Movement,
}

/// Something the owner did in the app. The frontend sends it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    CheckIn(Habit),
    /// Takes back today's check-in.
    UndoCheckIn(Habit),
    /// Says what one day is, and nothing about the same day of other weeks. It names the
    /// wanted kind instead of switching it, so that a repeated request changes nothing.
    SetDay {
        day: Date,
        kind: DayKind,
    },
    /// Says when the owner will move today, or that they won't. It replaces any answer
    /// from before.
    Answer(Answer),
    /// Says that the owner isn't feeling well and rests today: a Conscious Skip. It can be taken
    /// back without losing what they answered before, or that they set off.
    Rest,
    /// Takes back today's skip. After "not today", the day has no answer again.
    TakeBackSkip,
    /// Says that the owner is on their way, which is the second step of the Launch Sequence.
    /// It also starts the sequence before its time.
    SetOff,
    /// Says that the owner does this Tiny Version instead. It takes the place of the second
    /// step, and stands and ends as that does.
    ShrinkTo(TinyVersion),
    /// Says that the owner is in a meeting. It isn't a skip: the nudges that are still to come
    /// wait for half an hour, and the Launch Sequence is then at its first step.
    InMeeting,
    /// Says that the meeting is already over. The nudges stay as they are.
    EndMeeting,
    /// Says how the owner ate today. It does nothing if `day` is over, and it is no check-in for
    /// Movement.
    AnswerMeals {
        day: Date,
        answer: MealAnswer,
    },
    /// Asks for one push right now, to see whether it arrives. Each time sends another, on
    /// purpose: a repeated test is harmless, and one that got lost can be tried again.
    SendTest,
    /// Starts a week of test pushes. While one runs, it changes nothing.
    StartTestWeek,
    /// Ends the running test early, if there is one.
    StopTestWeek,
    /// Adds a note, or changes the one with the same id if it still has the text that the
    /// draft started from. If not, it changes nothing.
    WriteFuel(FuelDraft),
    /// Says whether a note is strong, one of those that hit hardest. It names the wanted
    /// state instead of switching it, so that a repeated request changes nothing.
    MarkFuel {
        id: FuelId,
        strong: bool,
    },
    /// It can be brought back for at least 24 hours.
    DeleteFuel(FuelId),
    RestoreFuel(FuelId),
    /// What only an older app still says, about what the owner watches on the treadmill. It
    /// changes nothing.
    SetAnime(Anime),
    /// Adds one more bottle of water. It names the day, which must still be today, and how many
    /// that makes, so that a repeated request adds no other.
    AddBottle {
        day: Date,
        makes: u8,
    },
    /// Takes the last one back, which leaves so many.
    UndoBottle {
        day: Date,
        leaves: u8,
    },
    /// Changes one of the settings from now on. It changes nothing if there is a
    /// [`Settings::conflict`].
    Set(Setting),
    /// Accepts the Theme that Mavie offers today, until its fortnight ends. It names the Theme, so
    /// that a late request accepts no other.
    AcceptTheme(Theme),
    /// Declines it, which is final for the fortnight.
    DeclineTheme(Theme),
    /// Ends an accepted Theme before its fortnight does.
    EndTheme(Theme),
    /// Answers the Boredom Question, or closes it. It does nothing if that doesn't stand today.
    AnswerBoredom(BoredomAnswer),
}

/// Tells one push subscription of a phone from the next. It is made from the subscription,
/// which stays in the backend, and gives nothing of it away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscriptionFingerprint(pub u64);

/// Something the rules react to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Owner(Action),
    /// The owner opened the app, or came back to it. Loading by itself doesn't count, and
    /// neither does anything else that an app nobody looks at can do.
    AppOpened,
    /// The wake time asked for in [`Outcome::next_wake`] came. It can arrive late or twice.
    AlarmFired,
    /// The phone gave its subscription, which gets the pushes from now on. This happens
    /// each time the app opens or loads by itself, mostly with the same one.
    PhoneSaved(SubscriptionFingerprint),
    /// The push service said that nothing sent to this subscription can arrive any more.
    PhoneGone(SubscriptionFingerprint),
    /// The push service took the push of a test week with this number.
    TestPushSent(u32),
    /// The phone tells when a push of a test week arrived. That can be days later, more
    /// than once, and before it is known that the push was sent.
    TestPushReceived(Receipt),
}

/// Everything Mavie remembers. Callers store it as they get it and never look inside.
///
/// It outlives every version of this code, so what was stored must stay readable:
/// a new field needs a default, and a stored name keeps its meaning.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// The first day of which everything is known that a Lapse goes by, which is when a version
    /// that keeps it first ran.
    remembers_since: Option<Date>,
    /// The last day on which the owner used the app in any way. From before that was kept, it is
    /// the day of the first event.
    last_used: Option<Date>,
    check_ins: Vec<CheckIn>,
    settings: Settings,
    home_weekdays_before: HomeWeekdaysBefore,
    days: Days,
    /// When an Office Day last became a Home Day on that day itself, by the phone's clock.
    home_since: Option<DateTime>,
    /// When the owner last took back "not today", by the phone's clock.
    skip_taken_back: Option<DateTime>,
    answers: Answers,
    set_off: Option<SetOff>,
    meeting: Option<Meeting>,
    /// What a slot that the owner moved today left behind.
    set_aside: SetAside,
    /// The last day of Rest.
    resting: Option<Date>,
    /// Those before it, because a Lapse passes over them.
    rested: BTreeSet<Date>,
    morning_push: MorningPush,
    meals: Meals,
    meal_push: MealPush,
    nudges: Nudges,
    nudge_notes: NudgeNotes,
    comeback_notes: ComebackNotes,
    test_weeks: TestWeeks,
    fuel: Notes,
    notes_of_days: NotesOfDays,
    /// Only kept, because an older version stored it.
    anime: Option<Anime>,
    bottles: Bottles,
    water_nudges: WaterNudges,
    wordings: Wordings,
    themes: Themes,
    proposed: Option<Proposed>,
    boredom: Boredom,
    absences: Absences,
    /// On how many days Mavie proposed to move on two days a week.
    days_proposing_two: u8,
    /// That of the newest check-in, also if it was undone since.
    last_celebration: Option<Celebration>,
    phone: Option<Phone>,
}

/// The phone that gets the pushes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Phone {
    subscription: SubscriptionFingerprint,
    /// Whether the push service said that the subscription is gone.
    #[serde(default)]
    gone: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct CheckIn {
    habit: Habit,
    /// The day it counts for, fixed when made so that travelling can't move it.
    day: Date,
}

impl CheckIn {
    fn today(habit: Habit, now: &Zoned) -> Self {
        Self {
            habit,
            day: day_of(now),
        }
    }
}

/// What the caller must do after an event: store the state, send the pushes and
/// replace any pending alarm with the next wake time.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub state: State,
    pub pushes: Vec<Push>,
    pub next_wake: Option<Timestamp>,
}

/// Applies one event. `now` carries the owner's time zone.
///
/// Repeating an event is harmless: requests are retried and alarms can fire twice. Only
/// [`Action::SendTest`] does the same again.
pub fn handle(mut state: State, now: &Zoned, event: Event) -> Outcome {
    let mut pushes = Vec::new();
    state.remembers_since.get_or_insert(day_of(now));
    state.last_used.get_or_insert(day_of(now));
    state.themes.begin(day_of(now));
    absence::begin(&mut state);
    let is_use = matches!(event, Event::Owner(_) | Event::AppOpened);
    let is_opening = event == Event::AppOpened;
    if is_use {
        absence::note_use(&mut state, now);
        boredom::note_use(&mut state, &event, now);
    }
    state.fuel.forget_deleted(now);
    state.notes_of_days.remember(now, &state.fuel);
    comeback::remember_note(&mut state, now);
    match event {
        Event::Owner(Action::CheckIn(habit)) => {
            let check_in = CheckIn::today(habit, now);
            skip::end_rest(&mut state, day_of(now));
            meeting::end(&mut state, now);
            if !state.check_ins.contains(&check_in) {
                state.check_ins.push(check_in);
                let celebration = Celebration::draw(now, state.last_celebration);
                state.last_celebration = Some(celebration);
            }
        }
        Event::Owner(Action::UndoCheckIn(habit)) => {
            let undone = CheckIn::today(habit, now);
            state.check_ins.retain(|check_in| *check_in != undone);
        }
        Event::Owner(Action::SetDay { day, kind }) => {
            days::set(&mut state, day, kind, now);
        }
        Event::Owner(Action::Answer(answer)) => {
            launch_sequence::answered(&mut state, answer, now);
            state.answers.set(day_of(now), answer);
        }
        Event::Owner(Action::SetOff) => launch_sequence::set_off(&mut state, None, now),
        Event::Owner(Action::ShrinkTo(tiny)) => {
            launch_sequence::set_off(&mut state, Some(tiny), now);
        }
        Event::Owner(Action::InMeeting) => meeting::start(&mut state, now),
        Event::Owner(Action::EndMeeting) => meeting::end(&mut state, now),
        Event::Owner(Action::Rest) => skip::rest(&mut state, now),
        Event::Owner(Action::TakeBackSkip) => {
            skip::take_back(&mut state, now);
        }
        Event::Owner(Action::AnswerMeals { day, answer }) => state.meals.set(day, answer, now),
        Event::Owner(Action::SendTest) => pushes.push(Push::test()),
        Event::Owner(Action::StartTestWeek) => state.test_weeks.start(now),
        Event::Owner(Action::StopTestWeek) => state.test_weeks.stop(now),
        Event::Owner(Action::WriteFuel(draft)) => state.fuel.write(draft, now),
        Event::Owner(Action::MarkFuel { id, strong }) => state.fuel.mark(id, strong),
        Event::Owner(Action::DeleteFuel(id)) => state.fuel.delete(id, now),
        Event::Owner(Action::RestoreFuel(id)) => state.fuel.restore(id),
        Event::Owner(Action::SetAnime(_)) => {}
        Event::Owner(
            Action::AddBottle { day, makes: count } | Action::UndoBottle { day, leaves: count },
        ) => state.bottles.set(day, count, now),
        Event::Owner(Action::Set(setting)) => settings::change(&mut state, setting, now),
        Event::Owner(Action::AcceptTheme(theme)) => {
            if proposal::take_answer(&mut state, Proposal::Theme(theme), now) {
                state.themes.accept(theme, day_of(now));
            }
        }
        Event::Owner(Action::DeclineTheme(theme)) => {
            proposal::take_answer(&mut state, Proposal::Theme(theme), now);
        }
        Event::Owner(Action::EndTheme(theme)) => state.themes.end(theme),
        Event::Owner(Action::AnswerBoredom(answer)) => boredom::answer(&mut state, answer, now),
        // Counted above.
        Event::AppOpened => {}
        Event::AlarmFired => {
            // The test push first, because the test measures how soon it arrives.
            pushes.extend(state.test_weeks.take_due(now));
            pushes.extend(morning_push::take_due(&mut state, now));
            let nudge = nudges::take_due(&mut state, now);
            if nudge.is_some() {
                boredom::nudged(&mut state, now);
            }
            pushes.extend(nudge);
            // After those for Movement, which both stay away from.
            pushes.extend(water_nudges::take_due(&mut state, now));
            pushes.extend(meal_push::take_due(&mut state, now));
            for push in &mut pushes {
                let places = state.settings.movement_places;
                state.wordings.take_next(push, places);
            }
        }
        Event::TestPushSent(number) => state.test_weeks.sent(number, now),
        Event::TestPushReceived(receipt) => state.test_weeks.received(receipt, now),
        Event::PhoneSaved(subscription) => {
            // Only a new subscription can work again after the old one is gone.
            if state.phone.map(|phone| phone.subscription) != Some(subscription) {
                state.phone = Some(Phone {
                    subscription,
                    gone: false,
                });
            }
        }
        Event::PhoneGone(subscription) => {
            // The answer can be late, and the phone may have a new subscription by then.
            let current = state.phone.get_or_insert(Phone {
                subscription,
                gone: true,
            });
            if current.subscription == subscription {
                current.gone = true;
                boredom::pushes_got_lost(&mut state, now);
            }
        }
    }
    state.test_weeks.follow_phone(now);
    morning_push::plan(&mut state, now);
    nudges::plan(&mut state, now);
    meal_push::plan(&mut state, now);
    water_nudges::plan(&mut state, now);
    if is_use {
        proposal::make(&mut state, is_opening, now);
    }
    let wakes = [
        state.test_weeks.next_wake(),
        state.morning_push.next_wake(),
        state.nudges.next_wake(),
        state.meal_push.next_wake(),
        state.water_nudges.next_wake(),
    ];
    Outcome {
        next_wake: wakes.into_iter().flatten().min(),
        state,
        pushes,
    }
}

/// What the owner's last word on moving that day comes down to.
fn answer_on(state: &State, day: Date) -> Option<Answer> {
    if skip::is_resting(state, day) {
        return Some(Answer::Skip);
    }
    state.answers.on(day)
}

/// Whether that day has a check-in for Movement.
fn has_moved(state: &State, day: Date) -> bool {
    let habit = Habit::Movement;
    state.check_ins.contains(&CheckIn { habit, day })
}

/// Whether the app still asks for Movement on that day: it is a Home Day on which the owner
/// neither started nor skipped, and not in an Absence.
fn wants_movement(state: &State, day: Date) -> bool {
    days::kind(state, day) == DayKind::Home
        && !has_moved(state, day)
        && answer_on(state, day) != Some(Answer::Skip)
        && !absence::is_absent(state, day)
}

/// The slot that `today` goes by without an answer.
fn unanswered_slot(state: &State, today: Date) -> Option<MovementSlot> {
    let reasons = [state.home_since, state.skip_taken_back];
    let of_today = reasons
        .into_iter()
        .flatten()
        .filter(|at| day_at(*at) == today);
    let slot_times = &state.settings.slot_times;
    state
        .answers
        .unanswered_slot(today, of_today.max(), slot_times)
}

/// In the week of `day`, from Monday to Sunday, by the days the check-ins count for.
fn days_moved(state: &State, day: Date) -> usize {
    let week = |day: Date| (day.iso_week_date().year(), day.iso_week_date().week());
    let of_day = week(day);
    // `handle` keeps no more than one check-in for a habit and day.
    let moved = |made: &&CheckIn| made.habit == Habit::Movement && week(made.day) == of_day;
    state.check_ins.iter().filter(moved).count()
}
