//! The list of exercises that the owner picks from, and what is known about each.

use crate::MovementPlace;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// Makes the list out of its groups, both in the order in which the owner sees them.
macro_rules! exercises {
    ($($group:ident: $($exercise:ident)+;)+) => {
        /// What an exercise is for, by which the list can be narrowed.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum ExerciseGroup {
            /// Those of the owner's own.
            Own,
            $($group,)+
        }

        impl ExerciseGroup {
            pub const ALL: &[Self] = &[Self::Own, $(Self::$group,)+];
        }

        /// One of the list. Its name is stored, and the app has the words for it. That name or, for
        /// one of the owner's own, their words tell it from all others for good.
        #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Exercise {
            $($($exercise,)+)+
            /// One that the owner named, just as they typed it.
            Own(String),
        }

        impl Exercise {
            /// Without those of the owner's own.
            pub const ALL: &[Self] = &[$($(Self::$exercise,)+)+];

            pub fn group(&self) -> ExerciseGroup {
                match self {
                    $($(Self::$exercise)|+ => ExerciseGroup::$group,)+
                    Self::Own(_) => ExerciseGroup::Own,
                }
            }
        }
    };
}

exercises! {
    Legs:
        LegPress LegExtension SeatedLegCurl LyingLegCurl SmithSquat BarbellSquat BodyweightSquat
        Lunge StepUp StandingCalfRaise SeatedCalfRaise HipAdduction;
    Glutes:
        HipThrust MachineHipThrust HipAbduction CableGluteKickback GluteKickback StiffLegDeadlift;
    Chest:
        MachineChestPress BenchPress InclineDumbbellPress PecDeck CableCrossover PushUp KneePushUp;
    Back:
        LatPulldown SeatedCableRow MachineRow BentOverRow DumbbellRow AssistedPullUp
        StraightArmPulldown Superman;
    Shoulders:
        MachineShoulderPress DumbbellShoulderPress LateralRaise FrontRaise ReverseFly FacePull;
    Arms:
        BarbellCurl AlternatingCurl HammerCurl PreacherCurl RopePushdown BarPushdown
        OverheadTricepsExtension BenchDip;
    Abs:
        Plank SidePlank Crunch MachineCrunch BicycleCrunch LegRaise;
    Cardio:
        Treadmill Bicycle Elliptical StairClimber RowingMachine Walk;
}

/// How much of an exercise a Routine has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Amount {
    Repetitions { sets: u8, repetitions: u8 },
    Seconds { sets: u8, seconds: u16 },
    Minutes(u16),
}

/// One of the numbers in an [`Amount`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmountPart {
    Sets,
    Repetitions,
    Seconds,
    Minutes,
}

/// What one tap does to a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Less,
    More,
}

impl AmountPart {
    /// The least and the most, and how much one tap changes.
    fn limits(self) -> (RangeInclusive<u16>, u16) {
        match self {
            Self::Sets => (1..=10, 1),
            Self::Repetitions => (1..=50, 1),
            Self::Seconds => (5..=300, 5),
            Self::Minutes => (1..=180, 1),
        }
    }

    /// The number one step less or more than `now`, or `None` where it goes no further.
    pub(crate) fn next(self, now: u16, step: Step) -> Option<u16> {
        let (range, by) = self.limits();
        let next = match step {
            Step::Less => now.checked_sub(by)?,
            Step::More => now + by,
        };
        range.contains(&next).then_some(next)
    }
}

impl Amount {
    /// The numbers that the owner can change, in order.
    pub fn parts(self) -> Vec<(AmountPart, u16)> {
        match self {
            Self::Repetitions { sets, repetitions } => vec![
                (AmountPart::Sets, sets.into()),
                (AmountPart::Repetitions, repetitions.into()),
            ],
            Self::Seconds { sets, seconds } => vec![
                (AmountPart::Sets, sets.into()),
                (AmountPart::Seconds, seconds),
            ],
            Self::Minutes(minutes) => vec![(AmountPart::Minutes, minutes)],
        }
    }

    /// The same with one step less or more of `part`, or `None` where it goes no further.
    pub fn step(mut self, part: AmountPart, step: Step) -> Option<Self> {
        let (_, now) = self.parts().into_iter().find(|it| it.0 == part)?;
        let next = part.next(now, step)?;
        match (&mut self, part) {
            (Self::Repetitions { sets, .. } | Self::Seconds { sets, .. }, AmountPart::Sets) => {
                *sets = next.try_into().ok()?;
            }
            (Self::Repetitions { repetitions, .. }, _) => *repetitions = next.try_into().ok()?,
            (Self::Seconds { seconds, .. }, _) => *seconds = next,
            (Self::Minutes(minutes), _) => *minutes = next,
        }
        Some(self)
    }
}

impl Exercise {
    /// How it is counted, with the numbers that it arrives with in a Routine.
    pub fn amount(&self) -> Amount {
        match self {
            Self::Plank | Self::SidePlank => Amount::Seconds {
                sets: 3,
                seconds: 30,
            },
            _ if self.group() == ExerciseGroup::Cardio => Amount::Minutes(10),
            _ => Amount::Repetitions {
                sets: 3,
                repetitions: 10,
            },
        }
    }

    pub fn is_bodyweight(&self) -> bool {
        matches!(
            self,
            Self::BodyweightSquat
                | Self::Lunge
                | Self::StepUp
                | Self::StandingCalfRaise
                | Self::HipThrust
                | Self::GluteKickback
                | Self::PushUp
                | Self::KneePushUp
                | Self::Superman
                | Self::BenchDip
                | Self::Plank
                | Self::SidePlank
                | Self::Crunch
                | Self::BicycleCrunch
                | Self::LegRaise
        )
    }

    /// The treadmill is a place of its own, also where it stands in a gym. Mavie doesn't know
    /// where the owner does one of their own, so it fits every place.
    pub fn is_possible_at(&self, place: MovementPlace) -> bool {
        if matches!(self, Self::Own(_)) {
            return true;
        }
        match place {
            MovementPlace::Gym => !matches!(self, Self::Treadmill | Self::Walk),
            MovementPlace::Treadmill => *self == Self::Treadmill,
            MovementPlace::Home => {
                self.is_bodyweight()
                    || matches!(
                        self,
                        Self::DumbbellRow
                            | Self::DumbbellShoulderPress
                            | Self::LateralRaise
                            | Self::FrontRaise
                            | Self::AlternatingCurl
                            | Self::HammerCurl
                            | Self::OverheadTricepsExtension
                            | Self::Walk
                    )
            }
            MovementPlace::Outside => matches!(self, Self::Bicycle | Self::Walk),
        }
    }
}
