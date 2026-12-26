//! The Theme: a small variation of Movement for a fortnight, if the owner wants it. It is one of
//! the [`Proposal`](crate::Proposal)s.

use crate::{Screen, Situation, TinyVersion};
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

const FORTNIGHT: i32 = 14;
/// How many the owner can choose from at once, if the activity got boring.
const CHOICES: usize = 3;

/// None needs anything to be bought. An app that doesn't know a name can't read the screen it is
/// in, so a new one can't simply be sent to every app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Songs that make the owner want to move.
    NewPlaylist,
    /// An episode that is only watched on the treadmill.
    SavedEpisode,
    /// An exercise that the owner used to like.
    OldFavorite,
    /// Faster for a while, and slower again.
    BackAndForth,
    /// A machine in the gym that the owner never used.
    SurpriseMachine,
    /// A podcast or an audiobook.
    WalkWithStory,
    /// Two songs, danced at home.
    DanceFloor,
    /// Ten minutes in the style of a favourite character. It isn't offered any more, but the owner
    /// may still have it, or an answer to it, from before.
    CharacterWorkout,
}

impl Theme {
    /// In the order in which they are offered.
    const OFFERED: [Self; 7] = [
        Self::NewPlaylist,
        Self::SavedEpisode,
        Self::OldFavorite,
        Self::BackAndForth,
        Self::SurpriseMachine,
        Self::WalkWithStory,
        Self::DanceFloor,
    ];

    /// Whether the owner can do it while they do that. The others need more than ten minutes at
    /// home, or something else to listen to than the episode. None goes along with the rest yet.
    fn fits(self, tiny: TinyVersion) -> bool {
        match tiny {
            TinyVersion::TreadmillEpisode => {
                matches!(self, Self::SavedEpisode | Self::BackAndForth)
            }
            TinyVersion::AtHome => matches!(
                self,
                Self::NewPlaylist | Self::BackAndForth | Self::DanceFloor | Self::CharacterWorkout
            ),
            TinyVersion::WalkOutside | TinyVersion::AtGym => false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Themes {
    /// The first day of the first fortnight, which is when a version with Themes first ran.
    count_from: Option<Date>,
    /// Those that had their turn since all of them last had one.
    had: Vec<Theme>,
    /// The day on which the last one had its turn. Its fortnight gets no other.
    last_turn: Option<Date>,
    /// The last one that the owner accepted and didn't end, and when.
    accepted: Option<(Theme, Date)>,
}

impl Themes {
    /// Must come before anything else happens on a first day.
    pub(crate) fn begin(&mut self, today: Date) {
        self.count_from.get_or_insert(today);
    }

    /// The one to offer in the fortnight of `today`, unless it had one.
    pub(crate) fn due(&self, today: Date) -> Option<Theme> {
        if self.is_same_fortnight(self.last_turn, today) {
            return None;
        }
        let is_new = |theme: &Theme| !self.had.contains(theme);
        let next = Theme::OFFERED.into_iter().find(is_new);
        next.or(Some(Theme::OFFERED[0]))
    }

    /// The ones to choose from, those that had no turn yet first. The one that the fortnight had is
    /// not among them: the owner didn't want it, or already goes by it.
    pub(crate) fn choices(&self, today: Date) -> Vec<Theme> {
        let is_over = !self.is_same_fortnight(self.last_turn, today);
        let of_fortnight = self.had.last().filter(|_| !is_over);
        let mut themes = Theme::OFFERED.to_vec();
        themes.retain(|theme| Some(theme) != of_fortnight);
        themes.sort_by_key(|theme| self.had.iter().position(|had| had == theme));
        themes.truncate(CHOICES);
        themes
    }

    /// Whether the owner could choose it. One that isn't offered any more can only come from a
    /// screen that an older version made.
    pub(crate) fn can_be_chosen(&self, theme: Theme, today: Date) -> bool {
        !Theme::OFFERED.contains(&theme) || self.choices(today).contains(&theme)
    }

    /// The fortnight of `today` gets no other, whatever the owner says to this one.
    pub(crate) fn take_turn(&mut self, theme: Theme, today: Date) {
        if Theme::OFFERED.iter().all(|theme| self.had.contains(theme)) {
            self.had.clear();
        }
        self.had.retain(|it| *it != theme);
        self.had.push(theme);
        self.last_turn = Some(today);
    }

    /// From now on until its fortnight ends.
    pub(crate) fn accept(&mut self, theme: Theme, today: Date) {
        self.accepted = Some((theme, today));
    }

    /// Changes nothing if the owner goes by another one now.
    pub(crate) fn end(&mut self, theme: Theme) {
        self.accepted.take_if(|(it, _)| *it == theme);
    }

    /// The one that the owner goes by on `today`.
    pub(crate) fn current(&self, today: Date) -> Option<Theme> {
        let (theme, since) = self.accepted?;
        self.is_same_fortnight(Some(since), today).then_some(theme)
    }

    fn is_same_fortnight(&self, day: Option<Date>, today: Date) -> bool {
        self.fortnight(day)
            .is_some_and(|it| Some(it) == self.fortnight(Some(today)))
    }

    fn fortnight(&self, day: Option<Date>) -> Option<i32> {
        let days = (day? - self.count_from?).get_days();
        Some(days.div_euclid(FORTNIGHT))
    }
}

impl Screen {
    /// The accepted Theme, where the owner is about to move or on their way. A Tiny Version only
    /// has one that fits it.
    pub fn theme_to_go_with(&self, now: &Zoned) -> Option<Theme> {
        let theme = self.theme?;
        let is_along = match self.situation(now) {
            Situation::GetUp(_) | Situation::OnTheWay => true,
            Situation::Tiny(tiny) => theme.fits(tiny),
            _ => false,
        };
        is_along.then_some(theme)
    }
}
