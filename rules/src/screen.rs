//! What the owner sees.

use crate::{
    Action, Answer, Celebration, CheckIn, Fuel, FuelDraft, FuelEntry, FuelId, FuelRefusal, Habit,
    MealAnswer, MovementSlot, Permission, PlannedDay, Proposal, PushRepair, PushTrouble, Settings,
    State, TestLog, Theme, TinyVersion, answer_on, comeback, day_of, days, days_moved, fuel,
    launch_sequence, meeting, meeting::MeetingShown, nudges, proposal, skip, sky::NIGHT_FROM,
    timestamp, unanswered_slot, water,
};
use jiff::{SignedDuration, Timestamp, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// How soon a check-in must be confirmed to be celebrated. Long enough for the app to lose
/// the answer and ask once more.
const CELEBRATED_WITHIN: SignedDuration = SignedDuration::from_secs(10);

/// How long the undo of a [`Bottle`](Action::AddBottle) is offered, beside Mavie's words about it.
pub const BOTTLE_UNDO_OFFERED_FOR: Duration = Duration::from_secs(10);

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
    pub(crate) days_moved: usize,
    /// The one of `fuel` to show on the home.
    #[serde(default)]
    pub(crate) note_of_day: Option<FuelId>,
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
    pub(crate) resting: bool,
    /// The slot that today goes by if it gets no answer: the Usual Slot, or the next one left
    /// if today became a Home Day, or a skip was taken back, too late for that. `None` if none
    /// was left, or if the backend is older than this.
    #[serde(default)]
    pub unanswered_slot: Option<MovementSlot>,
    /// Whether there is a phone that gets pushes, as far as the backend knows.
    #[serde(default)]
    pub(crate) gets_pushes: bool,
    /// When the last of today's Nudges goes out that were still to come, if there is a phone
    /// that gets it.
    #[serde(default)]
    pub(crate) last_nudge: Option<Timestamp>,
    /// Whether the owner set off today, also while something else matters more.
    #[serde(default)]
    pub(crate) set_off: bool,
    /// The Tiny Version they chose instead of the way there. An older app takes it for that,
    /// and its check-in is the same.
    #[serde(default)]
    pub(crate) tiny: Option<TinyVersion>,
    /// The same, for one that apps from before this field can't read. `tiny` is then empty. It
    /// takes no fifth one: see [`TinyVersion`].
    #[serde(default)]
    pub(crate) newer_tiny: Option<TinyVersion>,
    /// The last meeting, for as long as the Launch Sequence goes by it.
    #[serde(default)]
    pub(crate) meeting: Option<MeetingShown>,
    /// Whether today is a Home Day in a Lapse. An older app asks as on any other day.
    #[serde(default)]
    pub(crate) comeback: bool,
    /// The one of `fuel` that the Comeback leads with.
    #[serde(default)]
    pub(crate) note_of_comeback: Option<FuelId>,
    /// How many bottles of water the owner had today.
    #[serde(default)]
    pub bottles: u8,
    /// How the owner ate today, if they said so.
    #[serde(default)]
    pub meal_answer: Option<MealAnswer>,
    /// What the owner can set. An older app goes by what it is without that.
    #[serde(default)]
    pub settings: Settings,
    /// Until when Mavie doesn't sleep because of the slot that today goes by, if that is late. An
    /// older app lets them sleep all the same.
    #[serde(default)]
    pub(crate) up_until: Option<Timestamp>,
    /// Whether two days a week wait for an answer today, instead of three. When to show it is up
    /// to [`Screen::proposal`].
    #[serde(default)]
    pub(crate) proposes_two_days: bool,
    /// The Theme that waits for an answer today. When to show it is up to [`Screen::proposal`].
    #[serde(default)]
    pub(crate) offered_theme: Option<Theme>,
    /// The Theme that the owner accepted, until its fortnight ends.
    #[serde(default)]
    pub theme: Option<Theme>,
    /// Whether the Boredom Question waits for an answer today. When to show it is up to
    /// [`Screen::proposal`].
    #[serde(default)]
    pub(crate) asks_what_got_boring: bool,
    /// The Themes that the owner can choose from if that is the activity.
    #[serde(default)]
    pub themes_to_choose: Vec<Theme>,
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

    /// Whether something can come in the silent hours that the owner set, because a test week keeps
    /// its own.
    pub fn has_pushes_in_silence(&self) -> bool {
        self.test_week_ends.is_some()
    }

    /// The places for flowers on the hill, in order, and whether each is in bloom or a bud.
    ///
    /// There is always a bud for today until the owner moved, so that undoing the check-in
    /// finds one again. It says nothing about the days before, and neither may anything else.
    pub fn flowers(&self) -> Vec<bool> {
        let today = usize::from(!self.checked_in);
        let places = usize::from(self.settings.movement_target()).max(self.days_moved + today);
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

    pub(crate) fn notes(&self) -> impl Iterator<Item = &Fuel> {
        self.fuel.iter().filter_map(FuelEntry::note)
    }

    /// Whether it is still about today. If not, it must not be shown any more.
    pub fn is_for(&self, now: &Zoned) -> bool {
        self.day == day_of(now)
    }

    /// Whether this newer screen proves that `action`, taken at `at`, was not saved.
    /// About a check-in, another day's screen proves nothing. Notes and an accepted Theme
    /// belong to no day, and what a day is stays the same whenever it is asked.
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
            Action::AddBottle { day, makes: count } | Action::UndoBottle { day, leaves: count } => {
                *day == self.day && self.bottles != water::bounded(*count)
            }
            Action::Set(setting) => !self.settings.has(*setting),
            Action::EndTheme(theme) => self.theme == Some(*theme),
            // No screen shows test pushes. See `cannot_tell`.
            Action::SendTest => false,
            // Only an older app sends it, and it changes nothing.
            Action::SetAnime(_) => false,
            Action::AnswerMeals { day, answer } => {
                self.day == *day && self.meal_answer != Some(*answer)
            }
            _ if !self.is_for(at) => false,
            Action::CheckIn(habit) => *habit == self.habit && !self.checked_in,
            Action::UndoCheckIn(habit) => *habit == self.habit && self.checked_in,
            Action::Answer(answer) => self.answer != Some(*answer) || self.resting,
            Action::Rest => !self.resting,
            Action::TakeBackSkip => self.answer == Some(Answer::Skip),
            Action::SetOff => !self.set_off || self.chosen_tiny().is_some() || self.resting,
            Action::ShrinkTo(tiny) => self.chosen_tiny() != Some(*tiny) || self.resting,
            // These hide a meeting, so nothing proves that it is missing.
            Action::InMeeting if self.checked_in || self.is_office_day() => false,
            Action::InMeeting => self.meeting.is_none_or(|meeting| !meeting.is_running(at)),
            Action::EndMeeting => self.meeting.is_some_and(|meeting| !meeting.ended),
            // An offer that is gone proves nothing: its place may have been switched off.
            Action::AcceptTheme(theme) => self.theme != Some(*theme),
            Action::DeclineTheme(theme) => self.offered_theme == Some(*theme),
            Action::AnswerBoredom(_) => self.asks_what_got_boring,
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

/// When the last nudge of today's slot is over, if that is after Mavie would go to sleep.
fn up_until(state: &State, now: &Zoned) -> Option<Timestamp> {
    let night = timestamp(day_of(now), NIGHT_FROM, now)?;
    nudges::last_useful_until(state, now).filter(|until| *until > night)
}

/// Decides what the screen shows. Read-only.
pub fn screen(state: &State, now: &Zoned) -> Screen {
    let habit = Habit::Movement;
    let proposal = proposal::standing(state, day_of(now));
    let tiny = launch_sequence::tiny_version(state, day_of(now));
    let gets_pushes = state.phone.is_some_and(|phone| !phone.gone);
    let asks_what_got_boring =
        proposal == Some(Proposal::BoredomQuestion) && state.boredom.is_shown();
    let themes_to_choose = if asks_what_got_boring {
        state
            .themes
            .choices(day_of(now), state.settings.movement_places)
    } else {
        Vec::new()
    };
    Screen {
        day: day_of(now),
        habit,
        checked_in: state.check_ins.contains(&CheckIn::today(habit, now)),
        test_week_ends: state.test_weeks.ends(now),
        test_logs: state.test_weeks.logs(now),
        pushes_broken: state.phone.is_some_and(|phone| phone.gone),
        fuel: state.fuel.entries(now),
        days_moved: days_moved(state, day_of(now)),
        note_of_day: state.notes_of_days.on(day_of(now), &state.fuel),
        last_celebration: state.last_celebration,
        days: days::flippable(state, day_of(now)),
        answer: answer_on(state, day_of(now)),
        resting: skip::is_resting(state, day_of(now)),
        unanswered_slot: unanswered_slot(state, day_of(now)),
        gets_pushes,
        last_nudge: nudges::last_today(state, now).filter(|_| gets_pushes),
        set_off: launch_sequence::is_at_second_step(state, day_of(now)),
        tiny: tiny.filter(|tiny| tiny.is_known_to_every_app()),
        newer_tiny: tiny.filter(|tiny| !tiny.is_known_to_every_app()),
        meeting: meeting::shown(state, gets_pushes, now),
        comeback: comeback::is_due(state, day_of(now)),
        note_of_comeback: comeback::note(state, day_of(now)),
        bottles: state.bottles.on(day_of(now)),
        meal_answer: state.meals.on(day_of(now)),
        settings: state.settings.clone(),
        up_until: up_until(state, now),
        proposes_two_days: proposal == Some(Proposal::TwoDays),
        offered_theme: match proposal {
            Some(Proposal::Theme(theme)) => Some(theme),
            _ => None,
        },
        theme: state.themes.current(day_of(now)),
        asks_what_got_boring,
        themes_to_choose,
    }
}
