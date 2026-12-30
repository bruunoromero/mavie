//! The list of exercises that the owner picks from, and what is known about each.

use crate::MovementPlace;
use serde::{Deserialize, Serialize};

/// Makes the list out of its groups, both in the order in which the owner sees them.
macro_rules! exercises {
    ($($group:ident: $($exercise:ident)+;)+) => {
        /// What an exercise is for, by which the list can be narrowed.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum ExerciseGroup {
            $($group,)+
        }

        impl ExerciseGroup {
            pub const ALL: &[Self] = &[$(Self::$group,)+];
        }

        /// One of the list. Its name is stored, and the app has the words for it.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Exercise {
            $($($exercise,)+)+
        }

        impl Exercise {
            pub const ALL: &[Self] = &[$($(Self::$exercise,)+)+];

            pub fn group(self) -> ExerciseGroup {
                match self {
                    $($(Self::$exercise)|+ => ExerciseGroup::$group,)+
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

impl Exercise {
    /// How it is counted, with the numbers that it arrives with in a Routine.
    pub fn amount(self) -> Amount {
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

    pub fn is_bodyweight(self) -> bool {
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

    /// The treadmill is a place of its own, also where it stands in a gym.
    pub fn is_possible_at(self, place: MovementPlace) -> bool {
        match place {
            MovementPlace::Gym => !matches!(self, Self::Treadmill | Self::Walk),
            MovementPlace::Treadmill => self == Self::Treadmill,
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
