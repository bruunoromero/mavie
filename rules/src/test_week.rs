//! A week of test pushes at varied times, to learn whether pushes reach a locked phone.

use crate::{Push, Silence};
use jiff::{
    SignedDuration, Timestamp, ToSpan, Zoned,
    civil::{Date, DateTime, Time, time},
};
use serde::{Deserialize, Serialize};

/// It keeps these silent hours whatever the owner sets, so that every week measures the same.
const SILENCE: Silence = Silence {
    from: Time::midnight(),
    until: time(10, 30, 0, 0),
};
/// The day from the end of the silent hours to midnight, in equal parts that each get one push.
const PARTS_OF_DAY: i64 = 6;
const MINUTES_PER_PART: i64 = 135;
/// The rest of each part stays empty, so that two pushes are never close together.
const MINUTES_WITH_PUSHES: u64 = 105;
const SHORTEST_GAP: SignedDuration = SignedDuration::from_mins(30);
/// A push later than this is dropped. Well below the shortest gap, so that an alarm that
/// comes hours late can't send several at once.
const LATEST: SignedDuration = SignedDuration::from_mins(15);

/// A push that arrives within this time after its planned time arrived in time.
const IN_TIME: SignedDuration = SignedDuration::from_mins(2);
/// How far off the phone may be about when a push arrived, because its clock was set
/// before it reported. An arrival further before the planned time isn't about that push.
const PHONE_ERROR: SignedDuration = SignedDuration::from_mins(1);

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
    /// When its week started. It tells one week's pushes from another's.
    #[serde(default)]
    week: Option<Timestamp>,
    /// When the push service took it.
    #[serde(default)]
    sent: Option<Timestamp>,
    /// When it reached the phone.
    #[serde(default)]
    received: Option<Timestamp>,
}

/// The phone's word that a push of a test week arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub number: u32,
    /// How long before this report it arrived. The phone measures that with its own clock
    /// alone, so it doesn't matter whether that clock is right.
    pub arrived_ms_ago: i64,
}

/// The pushes of one test week whose time has come.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestLog {
    /// Newest first.
    pub pushes: Vec<LoggedPush>,
}

/// One push of a test week, with local times where the phone is now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggedPush {
    pub planned: DateTime,
    /// When the push service took it, if it is known to have done so.
    pub sent: Option<DateTime>,
    /// When it reached the phone, whether or not it was tapped.
    pub received: Option<DateTime>,
    pub arrival: Arrival,
}

/// What became of a push, counted from its planned time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arrival {
    /// Its time to arrive is not over, so it doesn't count yet, even if it arrived.
    Waiting,
    InTime,
    Late,
    /// Sent, but the phone told nothing so far.
    NotReceived,
    /// Dropped, refused by the push service or never tried. A push the phone received
    /// is never here.
    NotSent,
}

impl TestLog {
    pub fn count(&self, arrival: Arrival) -> usize {
        let pushes = self.pushes.iter();
        pushes.filter(|push| push.arrival == arrival).count()
    }

    /// How many pushes count.
    pub fn judged(&self) -> usize {
        self.pushes.len() - self.count(Arrival::Waiting)
    }

    /// The share that arrived in time, also of the pushes that were never sent. Rounded
    /// down, so that it can't seem to reach a goal it missed.
    pub fn percent_in_time(&self) -> Option<usize> {
        (100 * self.count(Arrival::InTime)).checked_div(self.judged())
    }
}

impl TestPush {
    fn arrival(&self, now: &Zoned) -> Arrival {
        let after = |at: Timestamp| at.duration_since(self.planned);
        if after(now.timestamp()) <= IN_TIME {
            return Arrival::Waiting;
        }
        match self.received {
            Some(received) if after(received) <= IN_TIME => Arrival::InTime,
            Some(_) => Arrival::Late,
            None if self.sent.is_some() => Arrival::NotReceived,
            None => Arrival::NotSent,
        }
    }
}

impl TestWeeks {
    pub fn start(&mut self, now: &Zoned) {
        if self.running.is_some() {
            return;
        }
        let week = TestWeek {
            started: now.timestamp(),
            ends: now.saturating_add(7.days()).timestamp(),
            next_push: now.timestamp(),
        };
        self.running = self.with_first_push_after(now, week);
    }

    /// Drops what was still to come. The pushes so far stay known, also those that should
    /// have arrived by now and got no alarm.
    pub fn stop(&mut self, now: &Zoned) {
        self.take_due(&now.saturating_sub(IN_TIME));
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
            self.running = self.with_first_push_after(now, week);
        }
    }

    pub fn next_wake(&self) -> Option<Timestamp> {
        self.running.as_ref().map(|week| week.next_push)
    }

    /// Goes past every push whose time has come and returns the one that is due, if any.
    /// Its time is then over, so asking again can't send it twice.
    pub fn take_due(&mut self, now: &Zoned) -> Option<Push> {
        let mut due = None;
        while let Some(week) = self
            .running
            .take_if(|week| week.next_push <= now.timestamp())
        {
            let planned = week.next_push;
            let number = self.pushes.last().map_or(1, |last| last.number + 1);
            self.pushes.push(TestPush {
                number,
                planned,
                week: Some(week.started),
                sent: None,
                received: None,
            });
            let is_late = now.timestamp().duration_since(planned) > LATEST;
            if !is_late && !SILENCE.is_at(now) {
                due = Some(number);
            }
            let after = planned.to_zoned(now.time_zone().clone());
            self.running = self.with_first_push_after(&after, week);
        }
        due.map(|number| {
            let push = Push {
                test_push: Some(number),
                ..Push::test()
            };
            push.only_before(SILENCE, now)
        })
    }

    pub fn sent(&mut self, number: u32, now: &Zoned) {
        if let Some(push) = self.numbered(number) {
            push.sent.get_or_insert(now.timestamp());
        }
    }

    /// Believes the phone as long as its answer is possible: after the planned time and not
    /// in the future.
    pub fn received(&mut self, receipt: Receipt, now: &Zoned) {
        let age = SignedDuration::from_millis(receipt.arrived_ms_ago.max(0));
        let Ok(received) = now.timestamp().checked_sub(age) else {
            return;
        };
        if let Some(push) = self.numbered(receipt.number)
            && received >= push.planned - PHONE_ERROR
        {
            let received = received.max(push.planned);
            push.received = Some(push.received.map_or(received, |first| first.min(received)));
        }
    }

    fn numbered(&mut self, number: u32) -> Option<&mut TestPush> {
        self.pushes.iter_mut().find(|push| push.number == number)
    }

    pub fn logs(&self, now: &Zoned) -> Vec<TestLog> {
        let local = |at: Timestamp| at.to_zoned(now.time_zone().clone()).datetime();
        // Pushes whose alarm is overdue belong in the log too.
        let mut up_to_now = self.clone();
        up_to_now.take_due(now);
        up_to_now
            .pushes
            .chunk_by(|one, next| one.week == next.week)
            .rev()
            .map(|week| TestLog {
                pushes: week
                    .iter()
                    .rev()
                    .map(|push| LoggedPush {
                        planned: local(push.planned),
                        sent: push.sent.map(local),
                        received: push.received.map(local),
                        arrival: push.arrival(now),
                    })
                    .collect(),
            })
            .collect()
    }

    /// Plans the next push of a week, or gives `None` if no more fit in it. Asking twice
    /// gives the same answer, as long as no push comes in between and the time zone stays
    /// the same.
    fn with_first_push_after(&self, after: &Zoned, week: TestWeek) -> Option<TestWeek> {
        let last = self.pushes.last().map(|push| push.planned);
        let next_push = after
            .date()
            .series(1.day())
            .take(9)
            .flat_map(|day| (0..PARTS_OF_DAY).map(move |part| (day, part)))
            .filter_map(|(day, part)| {
                let minutes = part * MINUTES_PER_PART + varied_minutes(week.started, day, part);
                let time = day.to_datetime(SILENCE.until) + minutes.minutes();
                Some(time.to_zoned(after.time_zone().clone()).ok()?.timestamp())
            })
            .find(|time| {
                *time > after.timestamp()
                    && last.is_none_or(|last| time.duration_since(last) >= SHORTEST_GAP)
            })
            .filter(|time| *time < week.ends)?;
        Some(TestWeek { next_push, ..week })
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
