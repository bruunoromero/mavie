//! On a new phone, Mavie asks once whether they may send notifications.

use crate::common;

use common::{Mavie, go_until};
use mavie_rules::{
    Action::{CheckIn, EndVacation},
    Habit::Movement,
    Mood, Permission, PushInvitation, Screen,
};

const NEW_PHONE: PushInvitation = PushInvitation {
    permission: Permission::NotAsked,
    is_installed: true,
    had_pushes: false,
    put_off: false,
    mood: Mood::Ready,
    is_on_vacation: false,
};

fn screen() -> Screen {
    Mavie::new().screen("2026-12-24 11:00")
}

#[test]
fn a_new_phone_is_asked() {
    assert!(NEW_PHONE.is_due());
}

#[test]
fn whoever_put_it_off_is_not_asked_again() {
    let invitation = PushInvitation {
        put_off: true,
        ..NEW_PHONE
    };
    assert!(!invitation.is_due());
}

#[test]
fn the_question_waits_until_mavie_is_awake() {
    let at = |mood| PushInvitation { mood, ..NEW_PHONE };
    assert!(!at(Mood::Asleep).is_due());
    assert!(at(Mood::Happy).is_due());
}

#[test]
fn the_question_waits_until_the_day_back_from_a_vacation() {
    let is_asked = |mavie: &Mavie, at: &str| {
        let screen = mavie.screen(at);
        let invitation = PushInvitation {
            mood: screen.mood(&mavie.now(at)),
            is_on_vacation: screen.is_on_vacation(),
            ..NEW_PHONE
        };
        invitation.is_due()
    };
    let mut mavie = Mavie::new();
    let at = "2026-12-24 11:00";
    assert!(is_asked(&mavie, at));

    mavie.owner(at, go_until("2026-12-29"));
    assert!(!is_asked(&mavie, at));
    mavie.owner(at, CheckIn(Movement));
    assert!(!is_asked(&mavie, at), "also after a check-in");
    assert!(is_asked(&mavie, "2026-12-29 09:00"));

    mavie.owner("2026-12-26 09:00", EndVacation);
    assert!(is_asked(&mavie, "2026-12-26 09:00"));
}

#[test]
fn a_browser_window_is_not_asked() {
    let invitation = PushInvitation {
        is_installed: false,
        ..NEW_PHONE
    };
    assert!(!invitation.is_due());
}

#[test]
fn whoever_answered_the_phone_is_not_asked() {
    for permission in [
        Permission::Subscribed,
        Permission::NotSubscribed,
        Permission::Blocked,
    ] {
        let invitation = PushInvitation {
            permission,
            ..NEW_PHONE
        };
        assert!(!invitation.is_due(), "asked although {permission:?}");
    }
}

/// Then the pushes have stopped, and the app says that instead.
#[test]
fn a_withdrawn_permission_is_trouble_and_not_a_first_question() {
    let invitation = PushInvitation {
        had_pushes: true,
        ..NEW_PHONE
    };
    assert!(!invitation.is_due());
    assert!(screen().push_trouble(Permission::NotAsked, true).is_some());
    assert!(screen().push_trouble(Permission::NotAsked, false).is_none());
}
