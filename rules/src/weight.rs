//! How much weight the owner moved in a set.

use crate::Step;
use serde::{Deserialize, Serialize};

/// The most, which has three digits before the comma.
const MOST: u32 = 999_990;
/// How much one tap changes.
const STEP: u32 = 2_500;

/// In grams, and never 0: that is no weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weight(u32);

/// What was typed can't be one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAWeight;

impl Weight {
    fn new(grams: u32) -> Option<Self> {
        (grams > 0).then_some(Self(grams))
    }

    /// In kilograms as the owner types them, with a comma or a point and also halfway through. An
    /// empty field is no weight, and so is 0.
    pub fn typed(text: &str) -> Result<Option<Self>, NotAWeight> {
        let text = text.trim();
        let (kilograms, hundredths) = text.split_once([',', '.']).unwrap_or((text, ""));
        let has_only =
            |it: &str, most| it.len() <= most && it.bytes().all(|it| it.is_ascii_digit());
        if !has_only(kilograms, 3) || !has_only(hundredths, 2) {
            return Err(NotAWeight);
        }
        // Both have digits alone, or nothing.
        let number = |it: &str| it.parse::<u32>().unwrap_or(0);
        let hundredths = number(&format!("{hundredths:0<2}"));
        Ok(Self::new(number(kilograms) * 1000 + hundredths * 10))
    }

    /// The whole kilograms, and the hundredths of one beyond them.
    pub fn kilograms(self) -> (u32, u32) {
        (self.0 / 1000, self.0 % 1000 / 10)
    }
}

/// `weight` with 2.5 kg less or more, or `None` where it goes no further. The least is none.
pub(crate) fn next(weight: Option<Weight>, step: Step) -> Option<Option<Weight>> {
    let now = weight.map_or(0, |it| it.0);
    match step {
        Step::Less if now == 0 => None,
        Step::Less => Some(Weight::new(now.saturating_sub(STEP))),
        Step::More => (now + STEP <= MOST).then(|| Weight::new(now + STEP)),
    }
}
