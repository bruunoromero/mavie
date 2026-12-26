//! What Mavie sends to the phone.

use crate::{FROM_PUSH, Page, Silence, wordings::FIRST};
use jiff::Zoned;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Long enough that a late push still shows up, as late.
const TEST_USEFUL_FOR: Duration = Duration::from_secs(60 * 60);

/// What a push says. The words are in `push` in `frontend/locales/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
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
    /// Another one once it is time to go, because the slot started or because of a Later.
    NudgeAfter,
    /// The first one after a Later that the owner didn't end.
    #[serde(rename = "nudge_after_meeting")]
    NudgeAfterLater,
    /// The last one of the series. More come for this slot only if the owner asks, by asking
    /// for a Later.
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
    /// Which of the ways to say it, counted from 1. Whoever doesn't know that one says the first,
    /// as an older phone does, which knows no others.
    #[serde(skip_serializing_if = "is_first")]
    pub wording: u8,
    /// What tapping it shows.
    pub opens: Page,
    /// How long it is still worth delivering to a phone that was out of reach.
    #[serde(skip)]
    pub useful_for: Duration,
    /// Which push of a test week it is. No two have the same number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_push: Option<u32>,
    /// One of the owner's Fuel notes, which the phone shows in place of the message's own words.
    /// An older one doesn't know it, so the message must do without. It is private: never log
    /// it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes it so")]
fn is_first(wording: &u8) -> bool {
    *wording == FIRST
}

impl Push {
    pub(crate) fn test() -> Self {
        Self {
            message: Message::Test,
            wording: FIRST,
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
    pub(crate) fn only_before(mut self, silence: Silence, now: &Zoned) -> Self {
        self.useful_for = self.useful_for.min(silence.begins_in(now));
        self
    }
}
