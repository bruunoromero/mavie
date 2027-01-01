//! What kind of device this is, as far as the browser tells.

use leptos::prelude::*;

/// Where whoever isn't signed in opened Mavie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Device {
    /// Opened from the Home Screen.
    Installed,
    /// A browser on an iPhone. The app on the Home Screen doesn't share its sign-in.
    IPhone,
    Android,
    /// Also an iPad, which mostly calls itself a Mac.
    Computer,
}

impl Device {
    pub fn this() -> Self {
        let user_agent = window().navigator().user_agent().unwrap_or_default();
        if user_agent.contains("Android") {
            Self::Android
        } else if is_installed() {
            Self::Installed
        } else if user_agent.contains("iPhone") {
            Self::IPhone
        } else {
            Self::Computer
        }
    }
}

/// Whether the app was opened from the Home Screen.
pub fn is_installed() -> bool {
    window()
        .match_media("(display-mode: standalone)")
        .is_ok_and(|query| query.is_some_and(|query| query.matches()))
}
