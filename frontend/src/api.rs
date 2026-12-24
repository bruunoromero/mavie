//! Calls to the backend.

use gloo_net::http::Request;
use mavie_rules::Screen;

/// The backend could not be reached or gave an unusable answer.
#[derive(Clone, Copy, Debug)]
pub struct Unavailable;

impl From<gloo_net::Error> for Unavailable {
    fn from(_: gloo_net::Error) -> Self {
        Self
    }
}

pub async fn fetch_screen() -> Result<Screen, Unavailable> {
    Ok(Request::get("/api/screen").send().await?.json().await?)
}
