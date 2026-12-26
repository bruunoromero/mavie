//! The Boredom Question: "What got boring?", asked on a calm home once Nudges for Movement got no
//! response for a while. It is one of the [`Proposal`](crate::Proposal)s.

use crate::{
    Action, Answer, Event, Page, Proposal, Screen, Setting, State, Theme, day_of, proposal,
    settings,
};
use jiff::{SignedDuration, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// How many days in a row without a response it takes.
const UNANSWERED_DAYS: usize = 4;
/// How long Mavie doesn't ask again.
const RESTS_FOR_DAYS: i64 = 14;
/// How soon after a Nudge a use of the app stands for a tap on it. iPhones don't tell more.
const TAPPED_WITHIN: SignedDuration = SignedDuration::from_hours(1);

/// What the owner says to it, by what follows, so that a repeated request changes nothing more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoredomAnswer {
    /// Nothing, which is fine too.
    Close,
    /// The time: the owner goes to change it.
    Times,
    /// The messages. See [`Settings::note_in_every_nudge`](crate::Settings::note_in_every_nudge).
    NoteInEveryNudge(bool),
    /// The messages, without any note that could make them the owner's own: they go to write one.
    WriteNote,
    /// What only an older app still offers. It then leads to a page of its own.
    Anime,
    /// The activity: this one goes along until the fortnight ends.
    Theme(Theme),
}

impl BoredomAnswer {
    /// Where the owner changes it, if that is somewhere else.
    pub fn leads_to(self) -> Option<Page> {
        match self {
            Self::Times => Some(Page::Times),
            Self::WriteNote => Some(Page::WriteFuel),
            Self::Close | Self::NoteInEveryNudge(_) | Self::Anime | Self::Theme(_) => None,
        }
    }
}

/// Changes nothing if the question doesn't stand any more.
pub(crate) fn answer(state: &mut State, answer: BoredomAnswer, now: &Zoned) {
    let today = day_of(now);
    let places = state.settings.movement_places;
    if !proposal::take_answer(state, Proposal::BoredomQuestion, now) {
        return;
    }
    match answer {
        BoredomAnswer::NoteInEveryNudge(in_every) => {
            settings::change(state, Setting::NoteInEveryNudge(in_every), now);
        }
        BoredomAnswer::Theme(theme) if state.themes.can_be_chosen(theme, today, places) => {
            state.themes.take_turn(theme, today);
            state.themes.accept(theme, today);
        }
        // The rest is up to the owner.
        BoredomAnswer::Close
        | BoredomAnswer::Times
        | BoredomAnswer::WriteNote
        | BoredomAnswer::Anime
        | BoredomAnswer::Theme(_) => {}
    }
}

impl Screen {
    /// What it means that the messages are boring: the owner's own words come more often. If they
    /// already do, they come as they did before.
    pub fn answer_about_messages(&self) -> BoredomAnswer {
        if self.notes().next().is_none() {
            return BoredomAnswer::WriteNote;
        }
        BoredomAnswer::NoteInEveryNudge(!self.settings.note_in_every_nudge)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Boredom {
    /// The days on which Nudges got no response, since there was one, or since the last question.
    /// No more than it takes.
    unanswered: BTreeSet<Date>,
    /// The last day with a Nudge or a response.
    nudged: Option<NudgedDay>,
    /// The day of the last question.
    last_asked: Option<Date>,
    /// Whether the owner said something about Movement since they opened the app. What the home
    /// says to that, such as the celebration of a check-in, comes before the question.
    is_put_off: bool,
}

impl Boredom {
    /// Goes by the days before `today` only: a response can still come today.
    pub(crate) fn is_due(&self, today: Date) -> bool {
        let is_rested = self
            .last_asked
            .is_none_or(|last| today >= last.saturating_add(RESTS_FOR_DAYS.days()));
        is_rested && self.unanswered.range(..today).count() >= UNANSWERED_DAYS
    }

    /// Whether the home may show the question, if it stands.
    pub(crate) fn is_shown(&self) -> bool {
        !self.is_put_off
    }

    /// The count starts anew, whatever the owner says.
    pub(crate) fn asked(&mut self, today: Date) {
        self.unanswered.clear();
        self.last_asked = Some(today);
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct NudgedDay {
    day: Date,
    /// Whether it can't be unanswered any more: there was a response, or a push didn't arrive.
    is_settled: bool,
}

/// A Nudge for Movement just went out.
pub(crate) fn nudged(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let last = state.boredom.nudged;
    // Travelling can bring back the day before.
    if last.is_some_and(|last| last.day > today) {
        return;
    }
    let last = last.filter(|last| last.day == today);
    state.boredom.nudged = Some(last.unwrap_or(NudgedDay {
        day: today,
        is_settled: false,
    }));
    if state.phone.is_none_or(|phone| phone.gone) {
        pushes_got_lost(state, now);
    }
    let Boredom {
        unanswered, nudged, ..
    } = &mut state.boredom;
    let is_open = nudged.is_some_and(|it| !it.is_settled);
    if is_open && unanswered.len() < UNANSWERED_DAYS {
        unanswered.insert(today);
    }
}

/// It is known that pushes of today didn't arrive.
pub(crate) fn pushes_got_lost(state: &mut State, now: &Zoned) {
    let today = day_of(now);
    let boredom = &mut state.boredom;
    if let Some(nudged) = boredom.nudged.as_mut().filter(|it| it.day == today) {
        nudged.is_settled = true;
        boredom.unanswered.remove(&today);
    }
}

/// Call it for every use of the app. A response begins the count anew, unless it was already full:
/// then Mavie still asks, once the home is calm. The Nudges that follow it on its day don't count
/// either.
pub(crate) fn note_use(state: &mut State, event: &Event, now: &Zoned) {
    let today = day_of(now);
    let word = match event {
        Event::Owner(action) => word(action),
        _ => Word::None,
    };
    if word != Word::None || *event == Event::AppOpened {
        state.boredom.is_put_off = word != Word::None;
    }
    let last_nudge = state.nudges.last_sent_at();
    let is_tap =
        last_nudge.is_some_and(|sent| now.timestamp().duration_since(sent) <= TAPPED_WITHIN);
    let nudged = state.boredom.nudged.map(|it| it.day);
    let is_response = match word {
        Word::AboutMoving => true,
        Word::AboutAsking => nudged == Some(today),
        Word::None => false,
    };
    let responds_to = match nudged {
        Some(day) if is_tap => day,
        // Travelling can bring back the day before.
        _ if is_response => nudged.map_or(today, |day| day.max(today)),
        _ => return,
    };
    state.boredom.nudged = Some(NudgedDay {
        day: responds_to,
        is_settled: true,
    });
    if state.boredom.is_due(responds_to) {
        state.boredom.unanswered.remove(&responds_to);
    } else {
        state.boredom.unanswered.clear();
    }
}

/// What an action says to Mavie's calls.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    /// Whether and how the owner moves, which is a response on any day and at any time.
    AboutMoving,
    /// The rest of what is about Movement, such as how Mavie asks for it. It is a response only
    /// once a Nudge went out that day. A slot is among it, which answers the question of the day.
    AboutAsking,
    /// Nothing.
    None,
}

fn word(action: &Action) -> Word {
    match action {
        Action::CheckIn(_)
        | Action::UndoCheckIn(_)
        | Action::SetDay { .. }
        | Action::Answer(Answer::Skip)
        | Action::Rest
        | Action::TakeBackSkip
        | Action::SetOff
        | Action::ShrinkTo(_)
        | Action::InMeeting
        | Action::EndMeeting => Word::AboutMoving,
        Action::Answer(Answer::Slot(_))
        | Action::SetAnime(_)
        | Action::AcceptTheme(_)
        | Action::DeclineTheme(_)
        | Action::EndTheme(_)
        | Action::AnswerBoredom(_)
        | Action::Set(
            Setting::SlotTime { .. }
            | Setting::FirstNudge(_)
            | Setting::Weekday { .. }
            | Setting::MovementPlace { .. }
            | Setting::MovementTarget(_)
            | Setting::NoteInEveryNudge(_),
        ) => Word::AboutAsking,
        Action::Set(
            Setting::WaterTarget(_)
            | Setting::BottleMl(_)
            | Setting::WaterTime { .. }
            | Setting::MealsAt(_)
            | Setting::SilentFrom(_)
            | Setting::SilentUntil(_),
        )
        | Action::AnswerMeals { .. }
        | Action::AddBottle { .. }
        | Action::UndoBottle { .. }
        | Action::WriteFuel(_)
        | Action::MarkFuel { .. }
        | Action::DeleteFuel(_)
        | Action::RestoreFuel(_)
        | Action::SendTest
        | Action::StartTestWeek
        | Action::StopTestWeek => Word::None,
    }
}
