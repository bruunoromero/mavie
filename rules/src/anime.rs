//! What older versions knew of an anime that the owner watches on the treadmill. Nothing goes by
//! it any more.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anime {
    name: String,
    next_episode: u32,
}
