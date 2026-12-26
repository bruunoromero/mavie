//! What older versions knew of Themes, small variations of Movement for a fortnight. Nothing goes
//! by them any more.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    NewPlaylist,
    SavedEpisode,
    OldFavorite,
    BackAndForth,
    SurpriseMachine,
    WalkWithStory,
    DanceFloor,
    CharacterWorkout,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Themes {
    count_from: Option<Date>,
    had: Vec<Theme>,
    last_turn: Option<Date>,
    accepted: Option<(Theme, Date)>,
}
