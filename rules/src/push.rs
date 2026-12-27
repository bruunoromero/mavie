//! What Mavie sends to the phone.

use crate::{FROM_PUSH, Page, Silence};
use jiff::Zoned;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// What a push says. The words are in `push` in `frontend/locales/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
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
    /// Another one once it is time to go, because the slot started or because of a Later.
    NudgeAfter,
    /// The first one after a Later that the owner didn't end.
    NudgeAfterLater,
    /// The last one of the series. More come for this slot only if the owner asks, by asking
    /// for a Later.
    NudgeLast,
    /// Any of them once the owner set off.
    NudgeOnTheWay,
    /// Any of them once it is a Tiny Version.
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

/// A push to send. The backend makes a declarative one of it, which the phone shows by itself
/// (docs/pushes.md). Only if it can't, it sends this as JSON to the service worker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Push {
    pub message: Message,
    /// Which of the ways to say it, counted from 1.
    #[serde(skip)]
    pub wording: u8,
    /// What tapping it shows.
    pub opens: Page,
    /// How long it is still worth delivering to a phone that was out of reach.
    #[serde(skip)]
    pub useful_for: Duration,
    /// One of the owner's Fuel notes, which the phone shows in place of the message's own words.
    /// It is private: never log it.
    #[serde(skip)]
    pub note: Option<String>,
}

impl Push {
    /// What a tap opens, without the app's own origin.
    pub fn address(&self) -> String {
        format!("{}{FROM_PUSH}", self.opens.path())
    }

    /// Every push needs this. Otherwise a phone that was out of reach could still get it in the
    /// silent hours.
    pub(crate) fn only_before(mut self, silence: Silence, now: &Zoned) -> Self {
        self.useful_for = self.useful_for.min(silence.begins_in(now));
        self
    }
}
