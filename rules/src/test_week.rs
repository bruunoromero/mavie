//! A week of test pushes at varied times, to learn whether pushes reach a locked phone.

use crate::{Message, Nudge, Page, SILENT_UNTIL, TEST_USEFUL_FOR, is_silent};
use jiff::{SignedDuration, Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

/// The day from the end of the silent hours to midnight, in equal parts that each get one push.
const PARTS_OF_DAY: i64 = 6;
const MINUTES_PER_PART: i64 = 135;
/// The rest of each part stays empty, so that two pushes are never close together.
const MINUTES_WITH_PUSHES: u64 = 105;
const SHORTEST_GAP: SignedDuration = SignedDuration::from_mins(30);
/// A push later than this is dropped. Well below the shortest gap, so that an alarm that
/// comes hours late can't send several at once.
const LATEST: SignedDuration = SignedDuration::from_mins(15);

/// Everything about test weeks: the running one and every push so far.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct TestWeeks {
    running: Option<TestWeek>,
    /// The pushes whose time has come, oldest first, kept after their week ends.
    pushes: Vec<TestPush>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TestWeek {
    /// Also what makes the times of one week differ from another's.
    started: Timestamp,
    ends: Timestamp,
    next_push: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TestPush {
    /// Never given to another push, in any week.
    number: u32,
    planned: Timestamp,
}

impl TestWeeks {
    pub fn start(&mut self, now: &Zoned) {
        if self.running.is_some() {
            return;
        }
        let started = now.timestamp();
        let ends = now.saturating_add(7.days()).timestamp();
        self.running = self
            .first_push_after(now, started, ends)
            .map(|next_push| TestWeek {
                started,
                ends,
                next_push,
            });
    }

    /// Drops what was still to come. The pushes so far stay known.
    pub fn stop(&mut self) {
        self.running = None;
    }

    /// The day the running test ends, where the phone is now.
    pub fn ends(&self, now: &Zoned) -> Option<Date> {
        let week = self.running.as_ref()?;
        Some(week.ends.to_zoned(now.time_zone().clone()).date())
    }

    /// Plans the next push again, in case the phone is now in another time zone. A push
    /// whose time has come is left for its alarm.
    pub fn follow_phone(&mut self, now: &Zoned) {
        if let Some(week) = self
            .running
            .take_if(|week| week.next_push > now.timestamp())
        {
            self.running = self
                .first_push_after(now, week.started, week.ends)
                .map(|next_push| TestWeek { next_push, ..week });
        }
    }

    pub fn next_wake(&self) -> Option<Timestamp> {
        self.running.as_ref().map(|week| week.next_push)
    }

    /// Goes past every push whose time has come and returns the one that is due, if any.
    /// It then counts as sent, so asking again can't send it twice.
    pub fn take_due(&mut self, now: &Zoned) -> Option<Nudge> {
        let mut due = None;
        while let Some(week) = self
            .running
            .take_if(|week| week.next_push <= now.timestamp())
        {
            let planned = week.next_push;
            let number = self.pushes.last().map_or(1, |last| last.number + 1);
            self.pushes.push(TestPush { number, planned });
            let is_late = now.timestamp().duration_since(planned) > LATEST;
            if !is_late && !is_silent(now) {
                due = Some(number);
            }
            let after = planned.to_zoned(now.time_zone().clone());
            self.running = self
                .first_push_after(&after, week.started, week.ends)
                .map(|next_push| TestWeek { next_push, ..week });
        }
        due.map(|number| Nudge {
            message: Message::Test,
            opens: Page::Notifications,
            useful_for: TEST_USEFUL_FOR,
            test_push: Some(number),
        })
    }

    /// Asking twice gives the same answer, as long as no push comes in between and the
    /// time zone stays the same.
    fn first_push_after(
        &self,
        after: &Zoned,
        started: Timestamp,
        ends: Timestamp,
    ) -> Option<Timestamp> {
        let last = self.pushes.last().map(|push| push.planned);
        after
            .date()
            .series(1.day())
            .take(9)
            .flat_map(|day| (0..PARTS_OF_DAY).map(move |part| (day, part)))
            .filter_map(|(day, part)| {
                let minutes = part * MINUTES_PER_PART + varied_minutes(started, day, part);
                let time = day.to_datetime(SILENT_UNTIL) + minutes.minutes();
                Some(time.to_zoned(after.time_zone().clone()).ok()?.timestamp())
            })
            .find(|time| {
                *time > after.timestamp()
                    && last.is_none_or(|last| time.duration_since(last) >= SHORTEST_GAP)
            })
            .filter(|time| *time < ends)
    }
}

/// Differs from day to day and from week to week, but is always the same for one push.
fn varied_minutes(week: Timestamp, day: Date, part: i64) -> i64 {
    let day = i64::from(day.year()) * 1000 + i64::from(day.day_of_year());
    let seed = week.as_millisecond() ^ ((day * PARTS_OF_DAY + part) << 20);
    // The mixing step of SplitMix64.
    let mut mixed = (seed as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((mixed ^ (mixed >> 31)) % MINUTES_WITH_PUSHES) as i64
}
