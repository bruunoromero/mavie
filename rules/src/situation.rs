//! The one thing that matters now, which is what the home shows.

use crate::{
    Answer, DayKind, FuelId, Mood, MovementSlot, PushTrouble, Screen, Sky, TinyVersion, later,
    later::LaterShown, mood, next_moment, next_of, on_day, sky, sky::NIGHT_FROM, timestamp,
};
use jiff::{Timestamp, Zoned, civil::Time};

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
    /// The Comeback, all day until night, in place of the question and all that follows from it:
    /// Mavie only offers Tiny Versions.
    Comeback,
    /// The owner picked this slot, and until it comes there is nothing to do.
    Planned(MovementSlot),
    /// The first step of the Launch Sequence, for the slot that the owner picked or the one
    /// that stands without an answer. It begins with the slot's first Nudge, and also follows a
    /// Later.
    GetUp(MovementSlot),
    /// The second step of the Launch Sequence: the owner set off and says when they arrive.
    /// Mavie stays up for that.
    OnTheWay,
    /// The owner chose something smaller and says when they start. It takes the place of the
    /// second step, and Mavie stays up for it too.
    Tiny(TinyVersion),
    /// Now isn't the moment, and Mavie waits for half an hour.
    Later,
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
    /// Whether it is one of its steps, which end in the check-in or in "can't right now".
    pub fn is_launch_sequence(self) -> bool {
        matches!(self, Self::GetUp(_) | Self::OnTheWay | Self::Tiny(_))
    }
}

impl Screen {
    /// Works for as long as the screen is about today, so the app can move on to the next
    /// situation without asking the backend. [`Screen::next_moment`] says when to look
    /// again.
    pub fn situation(&self, now: &Zoned) -> Situation {
        let today = self.today();
        match self.mood(now) {
            Mood::Happy => Situation::Started,
            Mood::Asleep if self.is_resting() => Situation::Resting,
            Mood::Asleep | Mood::Ready if self.is_at_second_step(today) => {
                let tiny = self.chosen_tiny();
                tiny.map_or(Situation::OnTheWay, Situation::Tiny)
            }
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
        match mood(sky(now), self.checked_in) {
            _ if self.is_resting() => Mood::Asleep,
            // The slot can be late, and so can nudges after a Later.
            Mood::Asleep if self.is_up_late(now) => Mood::Ready,
            mood => mood,
        }
    }

    /// When an open app must look again at what it shows.
    pub fn next_moment(&self, now: &Zoned) -> Timestamp {
        let of_later = self.later.map(|it| [it.back_at, it.up_until]);
        let of_slots = MovementSlot::ALL
            .into_iter()
            .flat_map(|slot| [self.settings.nudged_from(slot), self.starts(slot)])
            .filter_map(|at| timestamp(self.day, at, now));
        let of_offer = self.situation(now).is_launch_sequence().then(|| {
            // What `can_call_later` goes by.
            next_of(now, later::silence_begins_and_ends(&self.settings))
        });
        let moments = of_later.into_iter().flatten().chain(of_offer);
        let moments = moments.chain(of_slots).chain(self.up_until);
        let moments = moments.chain(self.moments_of_meals(now));
        let ahead = moments.filter(|at| *at > now.timestamp());
        ahead.fold(next_moment(now), Timestamp::min)
    }

    /// Whether Mavie may offer to call half an hour after the owner says "later".
    /// `trouble` is what the app says about pushes on this device.
    pub fn can_call_later(&self, trouble: Option<PushTrouble>, now: &Zoned) -> bool {
        self.gets_pushes && trouble.is_none() && later::ends_before_silence(&self.settings, now)
    }

    /// Whether Mavie may say that they will call for the slot that the owner picked. `trouble`
    /// is what the app says about pushes on this device, which must not contradict it.
    pub fn promises_nudge(&self, trouble: Option<PushTrouble>, now: &Zoned) -> bool {
        let is_ahead = self.last_nudge.is_some_and(|last| last > now.timestamp());
        let is_waiting = matches!(self.situation(now), Situation::Planned(_));
        is_waiting && is_ahead && trouble.is_none()
    }

    /// The words of the note to show on the home now, if there is one. On the way, or
    /// with a Tiny Version, there is one thing to do, and nothing to read. A Comeback leads with
    /// a note of its own.
    pub fn note_of_day(&self, now: &Zoned) -> Option<&str> {
        let situation = self.situation(now);
        let has_none = matches!(
            situation,
            Situation::OnTheWay | Situation::Tiny(_) | Situation::Comeback
        );
        self.words_of(self.note_of_day.filter(|_| !has_none))
    }

    /// The words of the note that the Comeback leads with, if it stands now and there is one.
    pub fn comeback_note(&self, now: &Zoned) -> Option<&str> {
        let is_due = self.situation(now) == Situation::Comeback;
        self.words_of(self.note_of_comeback.filter(|_| is_due))
    }

    fn words_of(&self, note: Option<FuelId>) -> Option<&str> {
        let note = self.notes().find(|it| Some(it.id) == note);
        note.map(|note| note.text.as_str())
    }

    /// The time at which Mavie calls again after a Later, if they may promise that. `trouble` is
    /// what the app says about pushes on this device, which must not contradict it.
    pub fn calls_again_at(&self, trouble: Option<PushTrouble>, now: &Zoned) -> Option<Time> {
        let later = self
            .later
            .filter(|it| it.is_running(now) && it.calls_back)?;
        let back_at = later.back_at.to_zoned(now.time_zone().clone());
        trouble.is_none().then(|| back_at.time())
    }

    fn is_up_late(&self, now: &Zoned) -> bool {
        let is_for_later = self.later.is_some_and(|it| it.up_until > now.timestamp());
        // Not in the small hours before that day begins for Mavie.
        let is_evening = now.datetime() >= on_day(self.day, NIGHT_FROM);
        let is_for_slot = self.up_until.is_some_and(|it| it > now.timestamp());
        is_for_later || (is_evening && is_for_slot)
    }

    pub(crate) fn is_office_day(&self) -> bool {
        self.today() == Some(DayKind::Office)
    }

    fn today(&self) -> Option<DayKind> {
        let today = self.days.iter().find(|it| it.day == self.day);
        today.map(|today| today.kind)
    }

    fn is_resting(&self) -> bool {
        self.resting && !self.checked_in && self.today() == Some(DayKind::Home)
    }

    /// Whether the owner is on their way, or chose a Tiny Version instead.
    fn is_at_second_step(&self, today: Option<DayKind>) -> bool {
        self.set_off && today == Some(DayKind::Home) && self.answer != Some(Answer::Skip)
    }

    /// The Later that the first step goes by, or that it waits for.
    fn current_later(&self, now: &Zoned) -> Option<LaterShown> {
        let is_over = |it: &LaterShown| it.is_early && it.up_until <= now.timestamp();
        self.later.filter(|it| !is_over(it))
    }

    fn home_day(&self, now: &Zoned) -> Situation {
        let later = self.current_later(now);
        if later.is_some_and(|it| it.is_running(now)) {
            return Situation::Later;
        }
        let picked = match self.answer {
            Some(Answer::Skip) => return Situation::Skipped,
            Some(Answer::Slot(slot)) => Some(slot),
            None => None,
        };
        if self.comeback {
            return Situation::Comeback;
        }
        if let Some(later) = later {
            return Situation::GetUp(later.slot);
        }
        match picked {
            Some(slot) if !self.is_nudged(slot, now) => Situation::Planned(slot),
            Some(slot) => Situation::GetUp(slot),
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

    /// What the owner can change the slot to, in order, once there is a plan. After "later", that
    /// is another one: the slot that waits already has its new time. A Comeback asks for none.
    pub fn slots_to_change_to(&self, now: &Zoned) -> Vec<MovementSlot> {
        let mut slots = self.slots_left(now);
        match self.situation(now) {
            Situation::Planned(_) => {}
            Situation::Later if !self.comeback => slots.retain(|slot| self.slot() != Some(*slot)),
            _ => slots.clear(),
        }
        slots
    }

    /// The slot that today goes by, if any. Picking it again changes nothing.
    pub fn slot(&self) -> Option<MovementSlot> {
        match self.answer {
            Some(Answer::Slot(slot)) => Some(slot),
            Some(Answer::Skip) => None,
            None => self.unanswered_slot,
        }
    }

    /// Whether the slot of the first step has come. Until then it is almost time. If a Later
    /// interrupted an early start, the owner wants to go long before the slot.
    pub fn slot_came(&self, now: &Zoned) -> bool {
        let Situation::GetUp(slot) = self.situation(now) else {
            return false;
        };
        let started_early = self.current_later(now).is_some_and(|later| {
            let back_at = later.back_at.to_zoned(now.time_zone().clone());
            self.is_ahead(slot, &back_at)
        });
        started_early || !self.is_ahead(slot, now)
    }

    /// Whether the question is how Mavie and the owner meet in the morning.
    pub fn says_good_morning(&self, now: &Zoned) -> bool {
        self.situation(now) == Situation::Question && sky(now) == Sky::Morning
    }

    fn is_nudged(&self, slot: MovementSlot, now: &Zoned) -> bool {
        on_day(self.day, self.settings.nudged_from(slot)) <= now.datetime()
    }

    fn is_ahead(&self, slot: MovementSlot, now: &Zoned) -> bool {
        on_day(self.day, self.starts(slot)) > now.datetime()
    }
}
