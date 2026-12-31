//! What the Host sees of the Invitations, and what they can do about them. Who may sign in, and
//! which data is whose, is up to the backend.

use serde::{Deserialize, Serialize};

/// The longest address that mail can be sent to.
const MOST_BYTES: usize = 254;

/// All that the Host is shown about somebody.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Invitation {
    pub address: String,
    /// Whether the person became an owner. Until then, the Invitation waits.
    pub has_joined: bool,
}

/// Something that only the Host may do. Twice is as good as once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostAction {
    /// Invites the person with this address, unless they already are, also in other capitals.
    Invite(String),
    /// Ends an Invitation as the Host saw it, and erases what the owner stored if they joined. It
    /// changes nothing if they joined since: the Host was never asked about their data.
    End(Invitation),
}

impl HostAction {
    /// Whether `invitations`, which are all there are, show that this happened.
    pub fn is_done_in(&self, invitations: &[Invitation]) -> bool {
        let is_there = |address: &str| {
            let mut all = invitations.iter();
            all.any(|it| is_same_address(&it.address, address))
        };
        match self {
            Self::Invite(address) => is_there(address),
            Self::End(ended) => !is_there(&ended.address),
        }
    }
}

/// Whether both are the address of the same person, whatever their capitals.
pub fn is_same_address(one: &str, other: &str) -> bool {
    one.eq_ignore_ascii_case(other)
}

/// What was typed as the address of a Google account, without the space around it, or `None` if it
/// can't be one. It isn't looked at any closer: only Google knows which addresses there are.
pub fn address_to_invite(typed: &str) -> Option<&str> {
    let address = typed.trim();
    let (name, domain) = address.split_once('@')?;
    let is_domain = domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@');
    let has_gap = address.contains(|it: char| it.is_whitespace() || it.is_control());
    (!name.is_empty() && is_domain && !has_gap && address.len() <= MOST_BYTES).then_some(address)
}
