//! Pushes can stop reaching the phone. The app says so, and how to fix it.

mod common;

use common::Mavie;
use mavie_rules::{
    Action::{CheckIn, SendTest, StartTestWeek, StopTestWeek},
    Event::{PhoneGone, PhoneSaved},
    Habit::Movement,
    Permission, PushRepair, PushTrouble, Screen, SubscriptionFingerprint,
};

const FIRST: SubscriptionFingerprint = SubscriptionFingerprint(1);
const SECOND: SubscriptionFingerprint = SubscriptionFingerprint(2);

/// Whether a phone that is subscribed hears that nothing arrives any more.
fn is_broken(screen: &Screen) -> bool {
    screen.push_trouble(Permission::Subscribed, true) == Some(PushTrouble::Gone)
}

#[test]
fn a_subscription_that_is_gone_breaks_the_pushes() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    assert!(!is_broken(&mavie.screen("2026-12-24 11:01")));

    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));

    assert!(is_broken(&mavie.screen("2026-12-24 12:01")));
}

#[test]
fn opening_the_app_with_the_same_dead_subscription_repairs_nothing() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));

    mavie.event("2026-12-24 13:00", PhoneSaved(FIRST));

    assert!(is_broken(&mavie.screen("2026-12-24 13:00")));
}

#[test]
fn a_new_subscription_repairs_the_pushes() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));

    mavie.event("2026-12-24 13:00", PhoneSaved(SECOND));

    assert!(!is_broken(&mavie.screen("2026-12-24 13:00")));
}

#[test]
fn late_news_about_an_old_subscription_does_not_break_the_new_one() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    mavie.event("2026-12-24 12:00", PhoneSaved(SECOND));

    mavie.event("2026-12-24 12:01", PhoneGone(FIRST));

    assert!(!is_broken(&mavie.screen("2026-12-24 12:02")));
}

/// Phones could subscribe before the rules kept track of it.
#[test]
fn a_subscription_the_rules_never_heard_of_can_be_gone_too() {
    let mut mavie = Mavie::new();

    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));
    mavie.event("2026-12-24 13:00", PhoneSaved(FIRST));

    assert!(is_broken(&mavie.screen("2026-12-24 13:00")));
}

#[test]
fn the_owner_hears_of_a_subscription_that_is_gone() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    let working = mavie.screen("2026-12-24 11:01");
    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));
    let broken = mavie.screen("2026-12-24 12:01");

    assert_eq!(working.push_trouble(Permission::Subscribed, true), None);
    assert_eq!(
        broken.push_trouble(Permission::Subscribed, true),
        Some(PushTrouble::Gone)
    );
}

#[test]
fn the_owner_hears_of_a_withdrawn_permission() {
    let screen = Mavie::new().screen("2026-12-24 11:00");

    assert_eq!(
        screen.push_trouble(Permission::Blocked, true),
        Some(PushTrouble::Blocked)
    );
    assert_eq!(
        screen.push_trouble(Permission::NotAsked, true),
        Some(PushTrouble::Withdrawn)
    );
}

/// Such as a computer, while the phone gets the pushes. Nothing stopped working there.
#[test]
fn a_device_that_never_had_pushes_is_left_alone() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));

    let screen = mavie.screen("2026-12-24 12:01");

    assert_eq!(screen.push_trouble(Permission::NotAsked, false), None);
    assert_eq!(screen.push_trouble(Permission::Blocked, false), None);
}

/// Such as after a repair that dropped the old subscription but got no new one.
#[test]
fn the_owner_hears_when_an_allowed_phone_could_not_be_subscribed() {
    let screen = Mavie::new().screen("2026-12-24 11:00");

    for had_pushes in [true, false] {
        assert_eq!(
            screen.push_trouble(Permission::NotSubscribed, had_pushes),
            Some(PushTrouble::NotSubscribed)
        );
    }
}

#[test]
fn a_subscription_that_is_gone_must_be_replaced_whatever_else_is_wrong() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    assert_eq!(
        mavie.screen("2026-12-24 11:01").push_repair(),
        PushRepair::Subscribe
    );

    // The permission may be gone too, so this doesn't ask for it.
    mavie.event("2026-12-24 12:00", PhoneGone(FIRST));
    assert_eq!(
        mavie.screen("2026-12-24 12:01").push_repair(),
        PushRepair::SubscribeAnew
    );

    mavie.event("2026-12-24 13:00", PhoneSaved(SECOND));
    assert_eq!(
        mavie.screen("2026-12-24 13:01").push_repair(),
        PushRepair::Subscribe
    );
}

#[test]
fn a_lost_test_is_explained_by_a_subscription_that_is_gone() {
    let mut mavie = Mavie::new();
    mavie.event("2026-12-24 11:00", PhoneSaved(FIRST));
    assert!(mavie.screen("2026-12-24 11:01").cannot_tell(&SendTest));

    mavie.event("2026-12-24 11:01", PhoneGone(FIRST));

    assert!(!mavie.screen("2026-12-24 11:02").cannot_tell(&SendTest));
}

#[test]
fn a_screen_tells_what_became_of_every_other_action() {
    let screen = Mavie::new().screen("2026-12-24 11:00");

    for action in [CheckIn(Movement), StartTestWeek, StopTestWeek] {
        assert!(!screen.cannot_tell(&action));
    }
}
