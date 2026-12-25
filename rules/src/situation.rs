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
    /// The slot that the owner picked has come, and Movement is up next.
    SlotCame(MovementSlot),
    /// The owner said "not today".
    Skipped,
    /// Movement is up next, because no slot is left to ask for.
    HomeDay,
    /// The same, but the backend is older than Home Days, so nothing can be planned.
    Unplanned,
}

impl Screen {
    /// Works for as long as the screen is about today, so the app can move on to the next
    /// situation without a connection. [`next_moment`](crate::next_moment) says when to ask
    /// again.
    pub fn situation(&self, now: &Zoned) -> Situation {
        match mood(sky(now), self.checked_in) {
            Mood::Happy => Situation::Started,
            Mood::Asleep => Situation::Night,
            Mood::Ready => match self.days.iter().find(|it| it.day == self.day) {
                Some(today) if today.kind == DayKind::Office => Situation::OfficeDay,
                Some(_) => self.home_day(now),
                None => Situation::Unplanned,
            },
        }
    }

    fn home_day(&self, now: &Zoned) -> Situation {
        match self.answer {
            Some(Answer::Skip) => Situation::Skipped,
            Some(Answer::Slot(slot)) if self.is_ahead(slot, now) => Situation::Planned(slot),
            Some(Answer::Slot(slot)) => Situation::SlotCame(slot),
            None if self.slots_left(now).is_empty() => Situation::HomeDay,
            None => Situation::Question,
        }
    }

    /// The slots that the owner can still pick today, in order.
    pub fn slots_left(&self, now: &Zoned) -> Vec<MovementSlot> {
        let slots = MovementSlot::ALL.into_iter();
        slots.filter(|slot| self.is_ahead(*slot, now)).collect()
    }

    /// Whether the owner picked a slot, before or after it came, and can still pick another.
    pub fn can_change_slot(&self, now: &Zoned) -> bool {
        let has_picked = matches!(
            self.situation(now),
            Situation::Planned(_) | Situation::SlotCame(_)
        );
        has_picked && !self.slots_left(now).is_empty()
    }

    /// Whether the question is how Mavie and the owner meet in the morning.
    pub fn says_good_morning(&self, now: &Zoned) -> bool {
        self.situation(now) == Situation::Question && sky(now) == Sky::Morning
    }

    fn is_ahead(&self, slot: MovementSlot, now: &Zoned) -> bool {
        self.day.to_datetime(slot.starts()) > now.datetime()
    }
}
