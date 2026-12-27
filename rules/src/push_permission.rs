//! Whether this device gets pushes, and what to do if it doesn't. Only the device itself can tell.

use crate::Mood;

/// How a device answers when it is asked for pushes. Only the device itself can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// Allowed, and the backend has its subscription.
    Subscribed,
    /// Allowed, but getting or saving a subscription failed.
    NotSubscribed,
    /// A tap can bring up the question.
    NotAsked,
    /// Only the device's settings can change it.
    Blocked,
}

/// Why pushes that used to arrive don't any more, by what the owner can do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushTrouble {
    /// The subscription is gone and must be replaced.
    Gone,
    /// Subscribing failed and can be tried again.
    NotSubscribed,
    /// The permission is gone and can be given again.
    Withdrawn,
    /// The permission can only be given again in the device's settings.
    Blocked,
}

/// How to make pushes arrive again. The permission may have to be given again first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushRepair {
    /// The current subscription will do, if there is one.
    Subscribe,
    /// The current subscription must be dropped first, because it is gone.
    SubscribeAnew,
}

/// What decides whether to ask the owner, without them looking for it, to allow pushes on this
/// device. The settings always offer it, whatever this says.
#[derive(Clone, Copy, Debug)]
pub struct PushInvitation {
    pub permission: Permission,
    /// Whether the app runs as an app of its own, and not in a browser's window.
    pub is_installed: bool,
    /// Whether this device ever was subscribed. Then it is a [`PushTrouble`] instead.
    pub had_pushes: bool,
    /// Whether the owner said "not now" on this device before.
    pub put_off: bool,
    pub mood: Mood,
    /// [`Screen::is_on_vacation`](crate::Screen::is_on_vacation).
    pub is_on_vacation: bool,
}

impl PushInvitation {
    pub fn is_due(self) -> bool {
        self.permission == Permission::NotAsked
            && self.is_installed
            && !self.had_pushes
            && !self.put_off
            // Whoever sleeps doesn't ask. The question waits for the day.
            && self.mood != Mood::Asleep
            // Nothing is asked in a Vacation.
            && !self.is_on_vacation
    }
}
