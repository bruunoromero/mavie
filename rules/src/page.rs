//! The pages of the app, which a tapped push can open.

use serde::{Deserialize, Serialize};

/// A page of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Home,
    /// The settings. Notifications were the first of them, and phones keep pushes and
    /// service workers that know the page by that name.
    Notifications,
    /// The owner's Fuel notes.
    Fuel,
    /// Where the owner writes one of them.
    WriteFuel,
    /// Where the owner says what they watch on the treadmill.
    Anime,
    /// Where the owner sets the times of all pushes, those of the Movement Slots first.
    Times,
    /// The home, where Mavie asks how the owner ate today. [`Screen::meals`] says whether it can
    /// be shown.
    Meals,
}

/// What follows the path of a [`Page`] in an address that a tapped push opened. Without it, the
/// app may go on with an unfinished note instead.
pub const FROM_PUSH: &str = "?tapped";

impl Page {
    /// Its path in the app's address. The service worker makes it from the name that the page
    /// has in JSON, so [`Page::at`] must find the page by that too.
    pub fn path(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Notifications => "/notifications",
            Self::Fuel => "/fuel",
            Self::WriteFuel => "/write_fuel",
            Self::Anime => "/anime",
            Self::Times => "/times",
            Self::Meals => "/meals",
        }
    }

    /// Any other path, such as one from a newer build, is home.
    pub fn at(path: &str) -> Self {
        let pages = [
            Self::Notifications,
            Self::Fuel,
            Self::WriteFuel,
            Self::Anime,
            Self::Times,
            Self::Meals,
        ];
        let page = pages
            .into_iter()
            .find(|page| page.path() == path.trim_end_matches('/'));
        page.unwrap_or(Self::Home)
    }
}
