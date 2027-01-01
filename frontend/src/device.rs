//! What kind of device this is, as far as the browser tells.

use leptos::prelude::*;

/// Where whoever isn't signed in opened Mavie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Device {
    /// Opened from the Home Screen.
    Installed,
    /// Safari on an iPhone. The app on the Home Screen doesn't share its sign-in.
    Safari,
    /// Another browser there, also one inside another app. Some can't add to the Home Screen.
    OtherOnIPhone,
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
            if is_safari(&user_agent) {
                Self::Safari
            } else {
                Self::OtherOnIPhone
            }
        } else {
            Self::Computer
        }
    }
}

/// All browsers of an iPhone call themselves Safari, but others add a name of their own or leave
/// out the version.
fn is_safari(user_agent: &str) -> bool {
    let mut names = user_agent
        .split(' ')
        .filter_map(|part| Some(part.split_once('/')?.0));
    user_agent.contains("Version/")
        && names
            .all(|name| ["Mozilla", "AppleWebKit", "Version", "Mobile", "Safari"].contains(&name))
}

/// Whether the app was opened from the Home Screen.
pub fn is_installed() -> bool {
    window()
        .match_media("(display-mode: standalone)")
        .is_ok_and(|query| query.is_some_and(|query| query.matches()))
}
