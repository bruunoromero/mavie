//! The words for the exercises of the list.

use crate::i18n::*;
use leptos::prelude::Oco;
use leptos_i18n::I18nContext;
use mavie_rules::{Amount, AmountPart, Exercise, ExerciseGroup, TrackedSet, Weight};

pub fn group_name(i18n: I18nContext<Locale>, group: ExerciseGroup) -> &'static str {
    match group {
        ExerciseGroup::Own => t_string!(i18n, exercise_groups.own),
        ExerciseGroup::Legs => t_string!(i18n, exercise_groups.legs),
        ExerciseGroup::Glutes => t_string!(i18n, exercise_groups.glutes),
        ExerciseGroup::Chest => t_string!(i18n, exercise_groups.chest),
        ExerciseGroup::Back => t_string!(i18n, exercise_groups.back),
        ExerciseGroup::Shoulders => t_string!(i18n, exercise_groups.shoulders),
        ExerciseGroup::Arms => t_string!(i18n, exercise_groups.arms),
        ExerciseGroup::Abs => t_string!(i18n, exercise_groups.abs),
        ExerciseGroup::Cardio => t_string!(i18n, exercise_groups.cardio),
    }
}

pub fn part_name(i18n: I18nContext<Locale>, part: AmountPart) -> &'static str {
    match part {
        AmountPart::Sets => t_string!(i18n, amount.sets),
        AmountPart::Repetitions => t_string!(i18n, amount.repetitions),
        AmountPart::Seconds => t_string!(i18n, amount.seconds),
        AmountPart::Minutes => t_string!(i18n, amount.minutes),
    }
}

/// Such as "3 × 10".
pub fn amount_words(i18n: I18nContext<Locale>, amount: Amount) -> String {
    match amount {
        Amount::Repetitions { sets, repetitions } => {
            t_string!(i18n, workout_plan.repetitions, sets, repetitions)
        }
        Amount::Seconds { sets, seconds } => {
            t_string!(i18n, workout_plan.seconds, sets, seconds)
        }
        Amount::Minutes(minutes) => t_string!(i18n, workout_plan.minutes, minutes),
    }
}

/// What so many of them are called below a large number.
pub fn unit(i18n: I18nContext<Locale>, part: AmountPart, count: u16) -> &'static str {
    match (part, count) {
        (AmountPart::Sets, _) => t_string!(i18n, workout.sets),
        (AmountPart::Repetitions, 1) => t_string!(i18n, workout.one_repetition),
        (AmountPart::Repetitions, _) => t_string!(i18n, workout.repetitions),
        (AmountPart::Seconds, _) => t_string!(i18n, workout.seconds),
        (AmountPart::Minutes, 1) => t_string!(i18n, workout.one_minute),
        (AmountPart::Minutes, _) => t_string!(i18n, workout.minutes),
    }
}

/// Such as "82,5", with the comma that Portuguese has.
pub fn kilograms(weight: Weight) -> String {
    match weight.kilograms() {
        (whole, 0) => whole.to_string(),
        (whole, hundredths) => format!("{whole},{hundredths:02}")
            .trim_end_matches('0')
            .to_owned(),
    }
}

/// What the owner did in one set, such as "82,5 kg × 10" or "10 repetições".
pub fn set_words(i18n: I18nContext<Locale>, part: AmountPart, set: TrackedSet) -> String {
    let TrackedSet { count, weight } = set;
    match weight.map(kilograms) {
        Some(weight) => t_string!(i18n, workout.with_weight, weight, count),
        None => format!("{count} {}", unit(i18n, part, count)),
    }
}

pub fn exercise_name(i18n: I18nContext<Locale>, exercise: &Exercise) -> Oco<'static, str> {
    let words = match exercise {
        Exercise::Own(name) => return name.clone().into(),
        Exercise::LegPress => t_string!(i18n, exercises.leg_press),
        Exercise::LegExtension => t_string!(i18n, exercises.leg_extension),
        Exercise::SeatedLegCurl => t_string!(i18n, exercises.seated_leg_curl),
        Exercise::LyingLegCurl => t_string!(i18n, exercises.lying_leg_curl),
        Exercise::SmithSquat => t_string!(i18n, exercises.smith_squat),
        Exercise::BarbellSquat => t_string!(i18n, exercises.barbell_squat),
        Exercise::BodyweightSquat => t_string!(i18n, exercises.bodyweight_squat),
        Exercise::Lunge => t_string!(i18n, exercises.lunge),
        Exercise::StepUp => t_string!(i18n, exercises.step_up),
        Exercise::StandingCalfRaise => t_string!(i18n, exercises.standing_calf_raise),
        Exercise::SeatedCalfRaise => t_string!(i18n, exercises.seated_calf_raise),
        Exercise::HipAdduction => t_string!(i18n, exercises.hip_adduction),
        Exercise::HipThrust => t_string!(i18n, exercises.hip_thrust),
        Exercise::MachineHipThrust => t_string!(i18n, exercises.machine_hip_thrust),
        Exercise::HipAbduction => t_string!(i18n, exercises.hip_abduction),
        Exercise::CableGluteKickback => t_string!(i18n, exercises.cable_glute_kickback),
        Exercise::GluteKickback => t_string!(i18n, exercises.glute_kickback),
        Exercise::StiffLegDeadlift => t_string!(i18n, exercises.stiff_leg_deadlift),
        Exercise::MachineChestPress => t_string!(i18n, exercises.machine_chest_press),
        Exercise::BenchPress => t_string!(i18n, exercises.bench_press),
        Exercise::InclineDumbbellPress => t_string!(i18n, exercises.incline_dumbbell_press),
        Exercise::PecDeck => t_string!(i18n, exercises.pec_deck),
        Exercise::CableCrossover => t_string!(i18n, exercises.cable_crossover),
        Exercise::PushUp => t_string!(i18n, exercises.push_up),
        Exercise::KneePushUp => t_string!(i18n, exercises.knee_push_up),
        Exercise::LatPulldown => t_string!(i18n, exercises.lat_pulldown),
        Exercise::SeatedCableRow => t_string!(i18n, exercises.seated_cable_row),
        Exercise::MachineRow => t_string!(i18n, exercises.machine_row),
        Exercise::BentOverRow => t_string!(i18n, exercises.bent_over_row),
        Exercise::DumbbellRow => t_string!(i18n, exercises.dumbbell_row),
        Exercise::AssistedPullUp => t_string!(i18n, exercises.assisted_pull_up),
        Exercise::StraightArmPulldown => t_string!(i18n, exercises.straight_arm_pulldown),
        Exercise::Superman => t_string!(i18n, exercises.superman),
        Exercise::MachineShoulderPress => t_string!(i18n, exercises.machine_shoulder_press),
        Exercise::DumbbellShoulderPress => t_string!(i18n, exercises.dumbbell_shoulder_press),
        Exercise::LateralRaise => t_string!(i18n, exercises.lateral_raise),
        Exercise::FrontRaise => t_string!(i18n, exercises.front_raise),
        Exercise::ReverseFly => t_string!(i18n, exercises.reverse_fly),
        Exercise::FacePull => t_string!(i18n, exercises.face_pull),
        Exercise::BarbellCurl => t_string!(i18n, exercises.barbell_curl),
        Exercise::AlternatingCurl => t_string!(i18n, exercises.alternating_curl),
        Exercise::HammerCurl => t_string!(i18n, exercises.hammer_curl),
        Exercise::PreacherCurl => t_string!(i18n, exercises.preacher_curl),
        Exercise::RopePushdown => t_string!(i18n, exercises.rope_pushdown),
        Exercise::BarPushdown => t_string!(i18n, exercises.bar_pushdown),
        Exercise::OverheadTricepsExtension => t_string!(i18n, exercises.overhead_triceps_extension),
        Exercise::BenchDip => t_string!(i18n, exercises.bench_dip),
        Exercise::Plank => t_string!(i18n, exercises.plank),
        Exercise::SidePlank => t_string!(i18n, exercises.side_plank),
        Exercise::Crunch => t_string!(i18n, exercises.crunch),
        Exercise::MachineCrunch => t_string!(i18n, exercises.machine_crunch),
        Exercise::BicycleCrunch => t_string!(i18n, exercises.bicycle_crunch),
        Exercise::LegRaise => t_string!(i18n, exercises.leg_raise),
        Exercise::Treadmill => t_string!(i18n, exercises.treadmill),
        Exercise::Bicycle => t_string!(i18n, exercises.bicycle),
        Exercise::Elliptical => t_string!(i18n, exercises.elliptical),
        Exercise::StairClimber => t_string!(i18n, exercises.stair_climber),
        Exercise::RowingMachine => t_string!(i18n, exercises.rowing_machine),
        Exercise::Walk => t_string!(i18n, exercises.walk),
    };
    words.into()
}
