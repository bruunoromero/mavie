//! Every behaviour of Mavie, in plain Rust.
//!
//! [`handle`] is the only way anything changes and [`screen`] is the only way to
//! see the result. This library decides what each push says and when, but knows nothing
//! about sending it, Cloudflare, HTTP or how a screen is drawn (ADR-0002). Time and random
//! choices are always passed in, never read here.

mod absence;
mod anime;
mod by_day;
mod celebration;
mod chance;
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
mod note_of_day;
mod nudge_notes;
mod nudges;
mod question;
mod situation;
mod skip;
mod test_week;
mod tiny_version;
mod turns;
mod water;
mod water_nudges;

pub use anime::Anime;
pub use celebration::Celebration;
use comeback::ComebackNotes;
use days::Days;
pub use days::{DayKind, PlannedDay};
use fuel::Notes;
pub use fuel::{Fuel, FuelDraft, FuelEntry, FuelId, FuelRefusal};
pub use in_bloom::InBloom;
use jiff::{
    SignedDuration, Timestamp, ToSpan, Zoned,
    civil::{Date, DateTime, Time, time},
};
use launch_sequence::SetOff;
use meal_push::MealPush;
use meals::Meals;
pub use meals::{MealAnswer, MealView, WayToMeals};
use meeting::{Meeting, MeetingShown};
use morning_push::MorningPush;
use note_of_day::NotesOfDays;
use nudge_notes::NudgeNotes;
use nudges::Nudges;
use question::Answers;
pub use question::{Answer, MovementSlot};
use serde::{Deserialize, Serialize};
pub use situation::Situation;
use std::{collections::BTreeSet, time::Duration};
use test_week::TestWeeks;
pub use test_week::{Arrival, LoggedPush, Receipt, TestLog};
pub use tiny_version::TinyVersion;
pub use water::BottleResponse;
use water::Bottles;
use water_nudges::WaterNudges;

const DAY_ENDS_AT_HOUR: i64 = 4;
/// No push is sent from midnight until then, except one the owner asks for.
const SILENT_UNTIL: Time = time(10, 30, 0, 0);
/// Long enough that a late push still shows up, as late.
const TEST_USEFUL_FOR: Duration = Duration::from_secs(60 * 60);
/// How many flowers the hill has room for in any week.
const FEWEST_FLOWERS: usize = 3;
/// How soon a check-in must be confirmed to be celebrated. Long enough for the app to lose
/// the answer and ask once more.
const CELEBRATED_WITHIN: SignedDuration = SignedDuration::from_secs(10);
/// How long the undo of a [`Bottle`](Action::AddBottle) is offered, beside Mavie's words about it.
pub const BOTTLE_UNDO_OFFERED_FOR: Duration = Duration::from_secs(10);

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
    /// Says what the owner watches on the treadmill, and which episode is next. It changes
    /// nothing if that makes no sense.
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
    days: Days,
    /// When an Office Day last became a Home Day on that day itself, by the phone's clock.
    home_since: Option<DateTime>,
    /// When the owner last took back "not today", by the phone's clock.
    skip_taken_back: Option<DateTime>,
    answers: Answers,
    set_off: Option<SetOff>,
    meeting: Option<Meeting>,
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
    anime: Option<Anime>,
    bottles: Bottles,
    water_nudges: WaterNudges,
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

/// A page of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Home,
    /// The settings. Notifications were the first of them, and phones keep pushes and
    /// service workers that know the page by that name.
    Notifications,
    /// The owner's Fuel notes.
    Fuel,
    /// Where the owner writes one of them.
    WriteFuel,
    /// Where the owner says what they watch on the treadmill.
    Anime,
    /// The home, where Mavie asks how the owner ate today. [`Screen::meals`] says whether it can
    /// be shown.
    Meals,
}

/// What follows the path of a [`Page`] in an address that a tapped push opened. Without it, the
/// app may go on with an unfinished note instead.
pub const FROM_PUSH: &str = "?tapped";

impl Page {
    /// Its path in the app's address. The service worker makes it from the name that the page
    /// has in JSON, so [`Page::at`] must find the page by that too.
    pub fn path(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Notifications => "/notifications",
            Self::Fuel => "/fuel",
            Self::WriteFuel => "/write_fuel",
            Self::Anime => "/anime",
            Self::Meals => "/meals",
        }
    }

    /// Any other path, such as one from a newer build, is home.
    pub fn at(path: &str) -> Self {
        let pages = [
            Self::Notifications,
            Self::Fuel,
            Self::WriteFuel,
            Self::Anime,
            Self::Meals,
        ];
        let page = pages
            .into_iter()
            .find(|page| page.path() == path.trim_end_matches('/'));
        page.unwrap_or(Self::Home)
    }
}

/// What a push says. The words are in `push` in `frontend/locales/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
    Test,
    /// When the owner will move today.
    Question,
    /// The Comeback, in place of the question.
    Comeback,
    /// The only one that comes in an Absence, once a week.
    Weekly,
    /// The first Nudge of a day, so that the owner can come to an end with their work.
    NudgeFirst,
    /// Another one before the slot.
    NudgeBefore,
    /// Another one once it is time to go, because the slot started or because of a meeting.
    NudgeAfter,
    /// The first one after a meeting that the owner didn't end.
    NudgeAfterMeeting,
    /// The last one of the series. More come for this slot only if the owner asks, by telling
    /// about a meeting.
    NudgeLast,
    /// Any of them once the owner set off.
    NudgeOnTheWay,
    /// Any of them once the owner chose a Tiny Version.
    NudgeTinyVersion,
    /// Any of them in a Lapse, until the owner chose something.
    NudgeComeback,
    /// Whether the owner ate in a way that did them good.
    Meals,
    /// To drink water, around midday. Like the two below, it must never say that the owner is
    /// behind, and no day gets the same one twice.
    WaterMidday,
    /// The same in the afternoon.
    WaterAfternoon,
    /// The same in the evening.
    WaterEvening,
}

/// A push to send. As JSON, it is what the phone receives. The backend adds the words and the
/// address to a declarative one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Push {
    pub message: Message,
    /// What tapping it shows.
    pub opens: Page,
    /// How long it is still worth delivering to a phone that was out of reach.
    #[serde(skip)]
    pub useful_for: Duration,
    /// Which push of a test week it is. No two have the same number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_push: Option<u32>,
    /// One of the owner's Fuel notes, which the phone shows in place of the message's own title.
    /// An older one doesn't know it, so the message must do without. It is private: never log
    /// it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Push {
    fn test() -> Self {
        Self {
            message: Message::Test,
            opens: Page::Notifications,
            useful_for: TEST_USEFUL_FOR,
            test_push: None,
            note: None,
        }
    }

    /// Whether the phone shows it by itself, without waking the app. That is the more reliable
    /// way (docs/pushes.md), but tells nobody that the push arrived. So those of a test week
    /// go through the service worker, which reports them.
    pub fn is_declarative(&self) -> bool {
        self.test_push.is_none()
    }

    /// What a tap opens, without the app's own origin.
    pub fn address(&self) -> String {
        format!("{}{FROM_PUSH}", self.opens.path())
    }

    /// Every push the owner didn't just ask for needs this. Otherwise a phone that was out
    /// of reach could still get it in the silent hours.
    fn only_before_silence(mut self, now: &Zoned) -> Self {
        self.useful_for = self.useful_for.min(until_silence(now));
        self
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

/// What the owner sees. The backend sends it and the frontend renders it. Either can be the
/// older one, so a new field needs a default, and must be one that an older app can ignore.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    /// The day it was made for.
    pub day: Date,
    pub habit: Habit,
    /// Whether `habit` has a check-in today.
    pub checked_in: bool,
    /// While a week of test pushes runs, the day it ends by itself.
    pub test_week_ends: Option<Date>,
    /// How the pushes of each test week arrived so far, newest week first. A week is here
    /// from its first push on, and stays after its end.
    pub test_logs: Vec<TestLog>,
    /// Whether pushes no longer reach the phone that last asked for them.
    pushes_broken: bool,
    /// The owner's notes to themselves, newest first.
    #[serde(default)]
    pub fuel: Vec<FuelEntry>,
    /// How many days of this week, Monday to Sunday, have a check-in for Movement.
    #[serde(default)]
    days_moved: usize,
    /// The one of `fuel` to show on the home.
    #[serde(default)]
    note_of_day: Option<FuelId>,
    /// That of the newest check-in. When to show it is up to [`Screen::celebration`]
    /// and [`Screen::todays_celebration`].
    #[serde(default)]
    last_celebration: Option<Celebration>,
    /// Today and the next six days, in order, which are all the owner can flip. Empty if the
    /// backend is older than Home Days.
    #[serde(default)]
    pub days: Vec<PlannedDay>,
    /// What the owner said about moving today, also while something else matters more.
    #[serde(default)]
    pub answer: Option<Answer>,
    /// Whether `answer` is a skip because the owner rests. An older app can't
    /// read a new `Answer`, and would have no screen at all.
    #[serde(default)]
    resting: bool,
    /// The slot that today goes by if it gets no answer: the Usual Slot, or the next one left
    /// if today became a Home Day, or a skip was taken back, too late for that. `None` if none
    /// was left, or if the backend is older than this.
    #[serde(default)]
    pub unanswered_slot: Option<MovementSlot>,
    /// Whether there is a phone that gets pushes, as far as the backend knows.
    #[serde(default)]
    gets_pushes: bool,
    /// When the last of today's Nudges goes out that were still to come, if there is a phone
    /// that gets it.
    #[serde(default)]
    last_nudge: Option<Timestamp>,
    /// Whether the owner set off today, also while something else matters more.
    #[serde(default)]
    set_off: bool,
    /// The Tiny Version they chose instead of the way there. An older app takes it for that,
    /// and its check-in is the same.
    #[serde(default)]
    tiny: Option<TinyVersion>,
    /// The last meeting, for as long as the Launch Sequence goes by it.
    #[serde(default)]
    meeting: Option<MeetingShown>,
    /// Whether today is a Home Day in a Lapse. An older app asks as on any other day.
    #[serde(default)]
    comeback: bool,
    /// The one of `fuel` that the Comeback leads with.
    #[serde(default)]
    note_of_comeback: Option<FuelId>,
    /// What the owner watches on the treadmill, once they said so.
    #[serde(default)]
    pub anime: Option<Anime>,
    /// How many bottles of water the owner had today.
    #[serde(default)]
    pub bottles: u8,
    /// How the owner ate today, if they said so.
    #[serde(default)]
    pub meal_answer: Option<MealAnswer>,
}

/// How a device answers when it is asked for pushes. Only the device itself can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// Allowed, and the backend has its subscription.
    Subscribed,
    /// Allowed, but getting or saving a subscription failed.
    NotSubscribed,
    /// A tap can bring up the question.
    NotAsked,
    /// Only the device's settings can change it.
    Blocked,
}

/// Why pushes that used to arrive don't any more, by what the owner can do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushTrouble {
    /// The subscription is gone and must be replaced.
    Gone,
    /// Subscribing failed and can be tried again.
    NotSubscribed,
    /// The permission is gone and can be given again.
    Withdrawn,
    /// The permission can only be given again in the device's settings.
    Blocked,
}

/// What decides whether to ask the owner, without them looking for it, to allow pushes on this
/// device. The settings always offer it, whatever this says.
#[derive(Clone, Copy, Debug)]
pub struct PushInvitation {
    pub permission: Permission,
    /// Whether the app runs as an app of its own, and not in a browser's window.
    pub is_installed: bool,
    /// Whether this device ever was subscribed. Then it is a [`PushTrouble`] instead.
    pub had_pushes: bool,
    /// Whether the owner said "not now" on this device before.
    pub put_off: bool,
    pub mood: Mood,
}

impl PushInvitation {
    pub fn is_due(self) -> bool {
        self.permission == Permission::NotAsked
            && self.is_installed
            && !self.had_pushes
            && !self.put_off
            // Whoever sleeps doesn't ask. The question waits for the day.
            && self.mood != Mood::Asleep
    }
}

/// How to make pushes arrive again. The permission may have to be given again first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushRepair {
    /// The current subscription will do, if there is one.
    Subscribe,
    /// The current subscription must be dropped first, because it is gone.
    SubscribeAnew,
}

impl Screen {
    /// What to tell the owner about pushes on this device, whatever page is open.
    /// `had_pushes` is whether it ever was subscribed.
    pub fn push_trouble(&self, permission: Permission, had_pushes: bool) -> Option<PushTrouble> {
        match permission {
            Permission::Subscribed => self.pushes_broken.then_some(PushTrouble::Gone),
            Permission::NotSubscribed => Some(PushTrouble::NotSubscribed),
            Permission::NotAsked => had_pushes.then_some(PushTrouble::Withdrawn),
            Permission::Blocked => had_pushes.then_some(PushTrouble::Blocked),
        }
    }

    /// What a tap on the button next to a [`PushTrouble`] must do.
    pub fn push_repair(&self) -> PushRepair {
        if self.pushes_broken {
            PushRepair::SubscribeAnew
        } else {
            PushRepair::Subscribe
        }
    }

    /// The places for flowers on the hill, in order, and whether each is in bloom or a bud.
    ///
    /// There is always a bud for today until the owner moved, so that undoing the check-in
    /// finds one again. It says nothing about the days before, and neither may anything else.
    pub fn flowers(&self) -> Vec<bool> {
        let today = usize::from(!self.checked_in);
        let places = FEWEST_FLOWERS.max(self.days_moved + today);
        (0..places).map(|place| place < self.days_moved).collect()
    }

    /// How to celebrate `action`, taken at `at`, now that this newer screen shows that it was
    /// saved. Only a check-in is celebrated, only on its day and never long after it.
    pub fn celebration(&self, action: &Action, at: &Zoned, now: &Zoned) -> Option<Celebration> {
        let is_celebrated = match action {
            Action::CheckIn(habit) => *habit == self.habit && self.is_for(at),
            _ => false,
        };
        let is_in_time = now.duration_since(at) <= CELEBRATED_WITHIN;
        self.todays_celebration()
            .filter(|_| is_celebrated && is_in_time)
    }

    /// How today's check-in was celebrated, for as long as there is one.
    pub fn todays_celebration(&self) -> Option<Celebration> {
        self.last_celebration.filter(|_| self.checked_in)
    }

    /// Why `draft` can't be saved as it is now, or `None` if it can.
    pub fn fuel_refusal(&self, draft: &FuelDraft) -> Option<FuelRefusal> {
        fuel::refusal(draft, &self.fuel)
    }

    /// Turns `draft` into a change of what is there now, for when the owner knows that the
    /// note was changed or deleted and wants to save their text anyway. For a note that is
    /// gone, that is a new note with `new_id`.
    pub fn overrule_fuel(&self, draft: &FuelDraft, new_id: FuelId) -> FuelDraft {
        let note = self.notes().find(|note| note.id == draft.id);
        let mut anyway = note.map_or_else(|| FuelDraft::new(new_id), FuelDraft::edit);
        anyway.text.clone_from(&draft.text);
        anyway
    }

    /// Whether `draft` is saved just as it is here.
    pub fn has_fuel(&self, draft: &FuelDraft) -> bool {
        self.notes()
            .any(|note| note.id == draft.id && note.text == draft.text.trim())
    }

    /// Whether `draft` has words that are saved nowhere else and must be kept, also when
    /// its note was deleted.
    pub fn needs_draft(&self, draft: &FuelDraft) -> bool {
        draft.is_changed() && !self.has_fuel(draft)
    }

    /// Whether an unfinished `draft` is found again by writing a new note, because there is
    /// no note in the list to find it at.
    pub fn continues_as_new(&self, draft: &FuelDraft) -> bool {
        draft.is_changed() && !self.notes().any(|note| note.id == draft.id)
    }

    /// Whether to invite the owner to write their first note.
    pub fn asks_for_first_fuel(&self) -> bool {
        self.fuel.is_empty()
    }

    fn notes(&self) -> impl Iterator<Item = &Fuel> {
        self.fuel.iter().filter_map(FuelEntry::note)
    }

    /// Whether it is still about today. If not, it must not be shown any more.
    pub fn is_for(&self, now: &Zoned) -> bool {
        self.day == day_of(now)
    }

    /// Whether this newer screen proves that `action`, taken at `at`, was not saved.
    /// About a check-in, another day's screen proves nothing. Notes and the anime belong to no
    /// day, and what a day is stays the same whenever it is asked.
    pub fn lacks(&self, action: &Action, at: &Zoned) -> bool {
        match action {
            Action::WriteFuel(draft) => !self.has_fuel(draft),
            Action::MarkFuel { id, strong } => self.fuel.iter().any(|entry| match entry {
                FuelEntry::Note { fuel, strong: is } => fuel.id == *id && is != strong,
                FuelEntry::Deleted(_) => false,
            }),
            Action::DeleteFuel(id) => self.notes().any(|note| note.id == *id),
            Action::RestoreFuel(id) => !self.notes().any(|note| note.id == *id),
            Action::SetDay { day, kind } => self
                .days
                .iter()
                .any(|it| it.day == *day && it.kind != *kind),
            Action::SetAnime(anime) => self.anime != anime.tidy(),
            Action::AddBottle { day, makes: count } | Action::UndoBottle { day, leaves: count } => {
                *day == self.day && self.bottles != water::bounded(*count)
            }
            // No screen shows test pushes. See `cannot_tell`.
            Action::SendTest => false,
            Action::AnswerMeals { day, answer } => {
                self.day == *day && self.meal_answer != Some(*answer)
            }
            _ if !self.is_for(at) => false,
            Action::CheckIn(habit) => *habit == self.habit && !self.checked_in,
            Action::UndoCheckIn(habit) => *habit == self.habit && self.checked_in,
            Action::Answer(answer) => self.answer != Some(*answer) || self.resting,
            Action::Rest => !self.resting,
            Action::TakeBackSkip => self.answer == Some(Answer::Skip),
            Action::SetOff => !self.set_off || self.tiny.is_some() || self.resting,
            Action::ShrinkTo(tiny) => self.tiny != Some(*tiny) || self.resting,
            // These hide a meeting, so nothing proves that it is missing.
            Action::InMeeting if self.checked_in || self.is_office_day() => false,
            Action::InMeeting => self.meeting.is_none_or(|meeting| !meeting.is_running(at)),
            Action::EndMeeting => self.meeting.is_some_and(|meeting| !meeting.ended),
            Action::StartTestWeek => self.test_week_ends.is_none(),
            Action::StopTestWeek => self.test_week_ends.is_some(),
        }
    }

    /// Whether `action` came too late to do anything, and trying again won't help: the note
    /// to bring back is gone for good.
    pub fn is_too_late(&self, action: &Action) -> bool {
        let Action::RestoreFuel(id) = action else {
            return false;
        };
        !self.fuel.contains(&FuelEntry::Deleted(*id)) && !self.notes().any(|note| note.id == *id)
    }

    /// Whether the owner must hear that `action`, whose answer got lost, may have failed,
    /// because this newer screen shows nothing about it. When pushes are broken, the
    /// screen already says why a test can't have arrived.
    pub fn cannot_tell(&self, action: &Action) -> bool {
        *action == Action::SendTest && !self.pushes_broken
    }
}

/// Applies one event. `now` carries the owner's time zone.
///
/// Repeating an event is harmless: requests are retried and alarms can fire twice. Only
/// [`Action::SendTest`] does the same again.
pub fn handle(mut state: State, now: &Zoned, event: Event) -> Outcome {
    let mut pushes = Vec::new();
    state.remembers_since.get_or_insert(day_of(now));
    state.last_used.get_or_insert(day_of(now));
    if matches!(event, Event::Owner(_) | Event::AppOpened) {
        absence::note_use(&mut state, now);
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
            let today = day_of(now);
            let was = state.days.kind(today);
            state.days.set(day, kind, today);
            if (was, state.days.kind(today)) == (DayKind::Office, DayKind::Home) {
                state.home_since = Some(now.datetime());
            }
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
        Event::Owner(Action::SetAnime(anime)) => {
            state.anime = anime.tidy().or(state.anime);
        }
        Event::Owner(
            Action::AddBottle { day, makes: count } | Action::UndoBottle { day, leaves: count },
        ) => state.bottles.set(day, count, now),
        // Counted above.
        Event::AppOpened => {}
        Event::AlarmFired => {
            // The test push first, because the test measures how soon it arrives.
            pushes.extend(state.test_weeks.take_due(now));
            pushes.extend(morning_push::take_due(&mut state, now));
            pushes.extend(nudges::take_due(&mut state, now));
            // After those for Movement, which both stay away from.
            pushes.extend(water_nudges::take_due(&mut state, now));
            pushes.extend(meal_push::take_due(&mut state, now));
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
            }
        }
    }
    state.test_weeks.follow_phone(now);
    morning_push::plan(&mut state, now);
    nudges::plan(&mut state, now);
    meal_push::plan(&mut state, now);
    water_nudges::plan(&mut state, now);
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

/// Decides what the screen shows. Read-only.
pub fn screen(state: &State, now: &Zoned) -> Screen {
    let habit = Habit::Movement;
    let gets_pushes = state.phone.is_some_and(|phone| !phone.gone);
    Screen {
        day: day_of(now),
        habit,
        checked_in: state.check_ins.contains(&CheckIn::today(habit, now)),
        test_week_ends: state.test_weeks.ends(now),
        test_logs: state.test_weeks.logs(now),
        pushes_broken: state.phone.is_some_and(|phone| phone.gone),
        fuel: state.fuel.entries(now),
        days_moved: days_moved(state, now),
        note_of_day: state.notes_of_days.on(day_of(now), &state.fuel),
        last_celebration: state.last_celebration,
        days: state.days.flippable(day_of(now)),
        answer: answer_on(state, day_of(now)),
        resting: skip::is_resting(state, day_of(now)),
        unanswered_slot: unanswered_slot(state, day_of(now)),
        gets_pushes,
        last_nudge: nudges::last_today(state, now).filter(|_| gets_pushes),
        set_off: launch_sequence::is_at_second_step(state, day_of(now)),
        tiny: launch_sequence::tiny_version(state, day_of(now)),
        meeting: meeting::shown(state, gets_pushes, now),
        comeback: comeback::is_due(state, day_of(now)),
        note_of_comeback: comeback::note(state, day_of(now)),
        anime: state.anime.clone(),
        bottles: state.bottles.on(day_of(now)),
        meal_answer: state.meals.on(day_of(now)),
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
    state.days.kind(day) == DayKind::Home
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
    state.answers.unanswered_slot(today, of_today.max())
}

/// In the week the owner is living, by the days the check-ins count for.
fn days_moved(state: &State, now: &Zoned) -> usize {
    let week = |day: Date| (day.iso_week_date().year(), day.iso_week_date().week());
    let this_week = week(day_of(now));
    // `handle` keeps no more than one check-in for a habit and day.
    let moved = |made: &&CheckIn| made.habit == Habit::Movement && week(made.day) == this_week;
    state.check_ins.iter().filter(moved).count()
}

/// The time of day as the hill shows it, whatever the phone's light or dark setting is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Morning,
    Afternoon,
    Sunset,
    Night,
}

/// When each sky begins, in the phone's time zone. The last one goes on until the first.
const SKIES: [(Time, Sky); 4] = [
    (time(5, 0, 0, 0), Sky::Morning),
    (time(12, 0, 0, 0), Sky::Afternoon),
    (time(17, 30, 0, 0), Sky::Sunset),
    (time(20, 0, 0, 0), Sky::Night),
];

/// Which sky to show. It isn't part of a [`Screen`], because the app shows it before
/// anything is loaded, and must be able to change it without a connection.
pub fn sky(now: &Zoned) -> Sky {
    let begun = SKIES.iter().rfind(|(begins, _)| *begins <= now.time());
    begun.map_or(Sky::Night, |(_, sky)| *sky)
}

/// When an open app must look again at what it shows, because a sky, a Movement Slot
/// or its Launch Sequence begins. Like the sky, it is asked for before anything is loaded. Once
/// there is a screen, [`Screen::next_moment`] knows more.
pub fn next_moment(now: &Zoned) -> Timestamp {
    let skies = SKIES.iter().map(|(begins, _)| *begins);
    let slots = MovementSlot::ALL.into_iter();
    let slots = slots.flat_map(|slot| [slot.nudged_from(), slot.starts()]);
    next_of(now, skies.chain(slots))
}

/// When the next of these times of day comes. There must be one at least.
fn next_of(now: &Zoned, times: impl IntoIterator<Item = Time, IntoIter: Clone>) -> Timestamp {
    let moments = times.into_iter();
    let later_today = moments.clone().filter(|at| *at > now.time()).min();
    let next = match later_today {
        Some(at) => now.with().time(at).build(),
        None => now.tomorrow().and_then(|tomorrow| {
            let first = moments.min().unwrap_or(Time::midnight());
            tomorrow.with().time(first).build()
        }),
    };
    // Fails only at the end of the calendar.
    next.map_or(Timestamp::MAX, |next| next.timestamp())
}

/// How Mavie is doing. There is no mood for a missed day, on purpose: they are never sad,
/// hurt or disappointed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// The day is over, or the owner rests.
    Asleep,
    /// The owner started today, and that is worth being happy about until the day ends.
    Happy,
    Ready,
}

/// Like the sky, it is shown before anything is loaded, and then `checked_in` is false.
pub fn mood(sky: Sky, checked_in: bool) -> Mood {
    match sky {
        _ if checked_in => Mood::Happy,
        Sky::Night => Mood::Asleep,
        Sky::Morning | Sky::Afternoon | Sky::Sunset => Mood::Ready,
    }
}

/// That time of a day by the phone's clock. `None` only at the end of the calendar.
fn timestamp(day: Date, at: Time, now: &Zoned) -> Option<Timestamp> {
    let at = day.to_datetime(at).to_zoned(now.time_zone().clone());
    Some(at.ok()?.timestamp())
}

fn is_silent(now: &Zoned) -> bool {
    now.time() < SILENT_UNTIL
}

/// The time left until midnight, when the silent hours start.
fn until_silence(now: &Zoned) -> Duration {
    let midnight = now.tomorrow().and_then(|tomorrow| tomorrow.start_of_day());
    midnight
        .ok()
        .and_then(|midnight| midnight.duration_since(now).try_into().ok())
        .unwrap_or_default()
}

/// The day the owner is living, which ends at 04:00 local time instead of midnight.
pub fn day_of(now: &Zoned) -> Date {
    day_at(now.datetime())
}

fn day_at(local_time: DateTime) -> Date {
    local_time.saturating_sub(DAY_ENDS_AT_HOUR.hours()).date()
}
