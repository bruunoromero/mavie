//! What the Host may ask for, and whether the list shows that it happened.

use mavie_rules::{HostAction, Invitation, address_to_invite};

fn invitation(address: &str, has_joined: bool) -> Invitation {
    Invitation {
        address: address.to_owned(),
        has_joined,
    }
}

#[test]
fn an_address_is_trimmed_and_otherwise_stays_as_it_was_typed() {
    for typed in ["Ana@Example.com", "  Ana@Example.com \n"] {
        assert_eq!(address_to_invite(typed), Some("Ana@Example.com"));
    }
    let longest = format!("{}@example.com", "a".repeat(242));
    assert_eq!(address_to_invite(&longest), Some(&*longest));
}

#[test]
fn what_cannot_be_an_address_is_refused() {
    let too_long = format!("{}@example.com", "a".repeat(243));
    for typed in [
        "",
        "  ",
        "ana",
        "ana@",
        "@example.com",
        "ana@example",
        "ana@.com",
        "ana@example.",
        "ana@example.com, bia@example.com",
        "ana silva@example.com",
        "ana@bia@example.com",
        "ana@exam\u{0}ple.com",
        &too_long,
    ] {
        assert_eq!(address_to_invite(typed), None, "{typed}");
    }
}

#[test]
fn an_invitation_is_made_once_its_address_is_there_in_any_capitals() {
    let invite = HostAction::Invite("ANA@example.com".to_owned());
    assert!(!invite.is_done_in(&[invitation("bia@example.com", true)]));
    for has_joined in [false, true] {
        assert!(invite.is_done_in(&[invitation("ana@example.com", has_joined)]));
    }
}

#[test]
fn an_invitation_is_over_once_it_is_gone_and_not_when_the_person_joined_meanwhile() {
    let end = HostAction::End(invitation("ana@example.com", false));
    assert!(end.is_done_in(&[invitation("bia@example.com", false)]));
    for has_joined in [false, true] {
        assert!(!end.is_done_in(&[invitation("ana@example.com", has_joined)]));
    }
}
