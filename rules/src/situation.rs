//! The one thing that matters now, which is what the home shows.

use crate::{Answer, DayKind, Mood, MovementSlot, Screen, Sky, mood, sky};
use jiff::Zoned;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situation {
    /// The owner checked in today, which comes before everything else.
    Started,
    /// Mavie sleeps, whatever the day was. A check-in is still possible.
    Night,
    /// Nothing is asked today, but the owner can still move.
    OfficeDay,
    /// Mavie asks when the owner will move. There is at least one slot left to pick.
    Question,
    /// The owner picked this slot, and until it comes there is nothing to do.
    Planned(MovementSlot),
    /// The first step of the Launch Sequence, for the slot that the owner picked or the one
    /// that stands without an answer. It begins with the slot's first Nudge.
    GetUp(MovementSlot),
    /// The second step of the Launch Sequence: the owner set off and says when they arrive.
    /// Mavie stays up for that.
    OnTheWay,
    /// The owner said "not today".
    Skipped,
    /// The owner isn't feeling well. Mavie sleeps too, and nothing is asked until the day ends.
    Resting,
    /// Movement is up next. There is no slot to go by, because today became a Home Day after
    /// the last one.
    HomeDay,
    /// The same, but the backend is older than Home Days, so nothing can be planned.
    Unplanned,
}

impl Situation {
    /// Whether it is one of its two steps, which end in the check-in or in "can't right now".
    pub fn is_launch_sequence(self) -> bool {
        matches!(self, Self::GetUp(_) | Self::OnTheWay)
    }
}

impl Screen {
    /// Works for as long as the screen is about today, so the app can move on to the next
    /// situation without asking the backend. [`next_moment`](crate::next_moment) says when to
    /// look again.
    pub fn situation(&self, now: &Zoned) -> Situation {
        let today = self.today();
        match self.mood(now) {
            Mood::Happy => Situation::Started,
            Mood::Asleep if self.is_resting() => Situation::Resting,
            Mood::Asleep | Mood::Ready if self.is_on_the_way(today) => Situation::OnTheWay,
            Mood::Asleep => Situation::Night,
            Mood::Ready => match today {
                Some(DayKind::Office) => Situation::OfficeDay,
                Some(DayKind::Home) => self.home_day(now),
                None => Situation::Unplanned,
            },
        }
    }

    /// How Mavie is doing, now that it is known what the owner said today.
    pub fn mood(&self, now: &Zoned) -> Mood {
        if self.is_resting() {
            Mood::Asleep
        } else {
            mood(sky(now), self.checked_in)
        }
    }

    fn today(&self) -> Option<DayKind> {
        let today = self.days.iter().find(|it| it.day == self.day);
        today.map(|today| today.kind)
    }

    fn is_resting(&self) -> bool {
        self.not_well && !self.checked_in && self.today() == Some(DayKind::Home)
    }

    fn is_on_the_way(&self, today: Option<DayKind>) -> bool {
        self.set_off && today == Some(DayKind::Home) && self.answer != Some(Answer::Skip)
    }

    fn home_day(&self, now: &Zoned) -> Situation {
        match self.answer {
            Some(Answer::Skip) => Situation::Skipped,
            Some(Answer::Slot(slot)) if !self.is_nudged(slot, now) => Situation::Planned(slot),
            Some(Answer::Slot(slot)) => Situation::GetUp(slot),
            None => match self.unanswered_slot {
                Some(slot) if self.is_nudged(slot, now) => Situation::GetUp(slot),
                _ if self.slots_left(now).is_empty() => Situation::HomeDay,
                _ => Situation::Question,
            },
        }
    }

    /// The slots that the owner can still pick today, in order.
    pub fn slots_left(&self, now: &Zoned) -> Vec<MovementSlot> {
        let slots = MovementSlot::ALL.into_iter();
        slots.filter(|slot| self.is_ahead(*slot, now)).collect()
    }

    /// Whether the owner picked a slot and can still pick another. Once its Launch Sequence
    /// began, "can't right now" is the way out.
    pub fn can_change_slot(&self, now: &Zoned) -> bool {
        matches!(self.situation(now), Situation::Planned(_)) && !self.slots_left(now).is_empty()
    }

    /// Whether the slot of the first step has come. Until then it is almost time.
    pub fn slot_came(&self, now: &Zoned) -> bool {
        matches!(self.situation(now), Situation::GetUp(slot) if !self.is_ahead(slot, now))
    }

    /// Whether the question is how Mavie and the owner meet in the morning.
    pub fn says_good_morning(&self, now: &Zoned) -> bool {
        self.situation(now) == Situation::Question && sky(now) == Sky::Morning
    }

    fn is_nudged(&self, slot: MovementSlot, now: &Zoned) -> bool {
        self.day.to_datetime(slot.nudged_from()) <= now.datetime()
    }

    fn is_ahead(&self, slot: MovementSlot, now: &Zoned) -> bool {
        self.day.to_datetime(slot.starts()) > now.datetime()
    }
}
