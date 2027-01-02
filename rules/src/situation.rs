//! The one thing that matters now, which is what the home shows.

use crate::{
    FuelId, Mood, PushTrouble, RunningWorkout, Screen, WelcomeStep, days, later, later::LaterShown,
    mood, next_moment, next_of, on_day, sky, sky::NIGHT_FROM, timestamp,
};
use jiff::{
    Timestamp, ToSpan, Zoned,
    civil::{Date, Time},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situation {
    /// A new owner isn't through this step of the welcome, which comes before everything else.
    Welcome(WelcomeStep),
    /// The owner is moving, which comes before all that follows.
    Workout,
    /// The owner checked in today, which comes before all that follows.
    Moved,
    /// Until the day back that it names, Mavie only wishes the owner a good vacation. It covers all
    /// that follows, also the night, in which Mavie sleeps.
    Vacation(Date),
    /// Mavie sleeps, whatever the day was. A check-in is still possible.
    Night,
    /// Mavie asks when the owner moves, once: they have a Mavie from before they could say so.
    AskWeek,
    /// Nothing is planned today, but the owner can still move, or pick a time.
    FreeDay,
    /// The Comeback, all day until night, in place of all that the time of the day brings: Mavie
    /// leads with a Tiny Version.
    Comeback,
    /// Mavie calls at this time, and until then there is nothing to do.
    Planned(Time),
    /// It is time. It begins with the day's first Nudge, and also follows a Later.
    GetUp,
    /// Now isn't the moment, and Mavie waits for half an hour.
    Later,
    /// The owner said "not today".
    Skipped,
}

impl Situation {
    /// Whether the owner can say there that they can't right now, and what fits better.
    pub fn has_ways_out(self) -> bool {
        matches!(self, Self::GetUp)
    }
}

impl Screen {
    /// Works for as long as the screen is about today, so the app can move on to the next
    /// situation without asking the backend. [`Screen::next_moment`] says when to look
    /// again.
    pub fn situation(&self, now: &Zoned) -> Situation {
        if let Some(step) = self.welcome {
            return Situation::Welcome(step);
        }
        match self.mood(now) {
            _ if self.workout(now).is_some() => Situation::Workout,
            Mood::Happy => Situation::Moved,
            Mood::Asleep | Mood::Ready if let Some(back) = self.back_on => {
                Situation::Vacation(back)
            }
            Mood::Asleep => Situation::Night,
            Mood::Ready if self.asks_for_week => Situation::AskWeek,
            Mood::Ready => self
                .time()
                .map_or(Situation::FreeDay, |at| self.movement_day(at, now)),
        }
    }

    /// How Mavie is doing, now that it is known what the owner said today.
    pub fn mood(&self, now: &Zoned) -> Mood {
        match mood(sky(now), self.checked_in) {
            // Not even at night does Mavie leave a new owner alone.
            _ if self.welcome.is_some() => Mood::Ready,
            // Not even a check-in ends it.
            _ if self.workout(now).is_some() => Mood::Ready,
            // The time can be late, and so can nudges after a Later.
            Mood::Asleep if self.is_up_late(now) => Mood::Ready,
            mood => mood,
        }
    }

    /// When an open app must look again at what it shows.
    pub fn next_moment(&self, now: &Zoned) -> Timestamp {
        let of_later = self.later.map(|it| [it.back_at, it.up_until]);
        let of_time = self.time().into_iter();
        let of_time = of_time
            .flat_map(|at| [self.settings.nudged_from(at), at])
            .filter_map(|at| timestamp(self.day, at, now));
        let situation = self.situation(now);
        // From the last minute before silence on, no time is left to pick.
        let last_pick = self.settings.silence.begins(self.day, now);
        let last_pick = last_pick
            .filter(|_| self.can_pick_time(now))
            .map(|it| it - 1.minute());
        let of_offer = situation.has_ways_out().then(|| {
            // What `can_call_later` goes by.
            next_of(now, later::silence_begins_and_ends(&self.settings))
        });
        let moments = of_later.into_iter().flatten().chain(of_offer);
        let moments = moments.chain(of_time).chain(last_pick).chain(self.up_until);
        let moments = moments.chain(self.workout.as_ref().map(RunningWorkout::ends_at));
        let moments = moments.chain(self.moments_of_meals(now));
        let ahead = moments.filter(|at| *at > now.timestamp());
        ahead.fold(next_moment(now), Timestamp::min)
    }

    /// Whether Mavie may offer to call half an hour after the owner says "later".
    /// `trouble` is what the app says about pushes on this device.
    pub fn can_call_later(&self, trouble: Option<PushTrouble>, now: &Zoned) -> bool {
        self.gets_pushes && trouble.is_none() && later::ends_before_silence(&self.settings, now)
    }

    /// Whether Mavie may say that they will call at the time of today. `trouble`
    /// is what the app says about pushes on this device, which must not contradict it.
    pub fn promises_nudge(&self, trouble: Option<PushTrouble>, now: &Zoned) -> bool {
        let is_ahead = self.last_nudge.is_some_and(|last| last > now.timestamp());
        let is_waiting = matches!(self.situation(now), Situation::Planned(_));
        is_waiting && is_ahead && trouble.is_none()
    }

    /// The words of the note to show on the home now, if there is one. A Comeback leads
    /// with a note of its own.
    pub fn note_of_day(&self, now: &Zoned) -> Option<&str> {
        let situation = self.situation(now);
        self.words_of(
            self.note_of_day
                .filter(|_| situation != Situation::Comeback),
        )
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
        let is_for_time = self.up_until.is_some_and(|it| it > now.timestamp());
        is_for_later || (is_evening && is_for_time)
    }

    /// The Later that says when it is time, or that this waits for.
    fn current_later(&self, now: &Zoned) -> Option<LaterShown> {
        let is_over = |it: &LaterShown| it.is_early && it.up_until <= now.timestamp();
        self.later.filter(|it| !is_over(it))
    }

    fn movement_day(&self, at: Time, now: &Zoned) -> Situation {
        let later = self.current_later(now);
        if later.is_some_and(|it| it.is_running(now)) {
            return Situation::Later;
        }
        if self.skipped {
            return Situation::Skipped;
        }
        if self.comeback {
            return Situation::Comeback;
        }
        if later.is_some() {
            return Situation::GetUp;
        }
        if self.has_come(self.settings.nudged_from(at), now) {
            Situation::GetUp
        } else {
            Situation::Planned(at)
        }
    }

    /// Whether something about today can be different there: another time, "not today", or that the
    /// owner has moved already.
    pub fn can_change_today(&self, now: &Zoned) -> bool {
        matches!(
            self.situation(now),
            Situation::Comeback | Situation::Planned(_) | Situation::Later
        )
    }

    /// Whether the owner can pick a time for today there, and one is left.
    pub fn can_pick_time(&self, now: &Zoned) -> bool {
        let is_offered = self.situation(now) == Situation::FreeDay || self.can_change_today(now);
        is_offered && self.suggested_time(self.day, now).is_some()
    }

    /// Whether the time has come, now that Mavie calls. Until then it is almost time. If a Later
    /// ended before that, the owner wants to go long before it.
    pub fn time_came(&self, now: &Zoned) -> bool {
        let Some(at) = self
            .time()
            .filter(|_| self.situation(now) == Situation::GetUp)
        else {
            return false;
        };
        let goes_early = self.current_later(now).is_some_and(|later| {
            let back_at = later.back_at.to_zoned(now.time_zone().clone());
            !self.has_come(at, &back_at)
        });
        goes_early || self.has_come(at, now)
    }

    /// Another time that the owner picked for today, until it comes, where what matters more than
    /// it hides it: that of a Comeback.
    pub fn new_time(&self, now: &Zoned) -> Option<Time> {
        let today = self.today().filter(|it| it.is_different())?;
        let is_hidden = self.situation(now) == Situation::Comeback;
        today
            .time
            .filter(|at| is_hidden && !self.has_come(*at, now))
    }

    fn has_come(&self, at: Time, now: &Zoned) -> bool {
        !days::is_ahead(self.day, at, now)
    }
}
