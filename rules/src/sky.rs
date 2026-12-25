//! The sky and Mavie's mood, which the app shows before anything is loaded.

use crate::{MovementSlot, clock::next_of};
use jiff::{
    Timestamp, Zoned,
    civil::{Time, time},
};

/// The time of day as the hill shows it, whatever the phone's light or dark setting is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Morning,
    Afternoon,
    Sunset,
    Night,
}

/// When each sky begins, in the phone's time zone. The last one goes on until the first.
const SKIES: [(Time, Sky); 4] = [
    (time(5, 0, 0, 0), Sky::Morning),
    (time(12, 0, 0, 0), Sky::Afternoon),
    (time(17, 30, 0, 0), Sky::Sunset),
    (time(20, 0, 0, 0), Sky::Night),
];

/// Which sky to show. It isn't part of a [`Screen`], because the app shows it before
/// anything is loaded, and must be able to change it without a connection.
pub fn sky(now: &Zoned) -> Sky {
    let begun = SKIES.iter().rfind(|(begins, _)| *begins <= now.time());
    begun.map_or(Sky::Night, |(_, sky)| *sky)
}

/// When an open app must look again at what it shows, because a sky, a Movement Slot
/// or its Launch Sequence begins. Like the sky, it is asked for before anything is loaded. Once
/// there is a screen, [`Screen::next_moment`] knows more.
pub fn next_moment(now: &Zoned) -> Timestamp {
    let skies = SKIES.iter().map(|(begins, _)| *begins);
    let slots = MovementSlot::ALL.into_iter();
    let slots = slots.flat_map(|slot| [slot.nudged_from(), slot.starts()]);
    next_of(now, skies.chain(slots))
}

/// How Mavie is doing. There is no mood for a missed day, on purpose: they are never sad,
/// hurt or disappointed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// The day is over, or the owner rests.
    Asleep,
    /// The owner started today, and that is worth being happy about until the day ends.
    Happy,
    Ready,
}

/// Like the sky, it is shown before anything is loaded, and then `checked_in` is false.
pub fn mood(sky: Sky, checked_in: bool) -> Mood {
    match sky {
        _ if checked_in => Mood::Happy,
        Sky::Night => Mood::Asleep,
        Sky::Morning | Sky::Afternoon | Sky::Sunset => Mood::Ready,
    }
}
