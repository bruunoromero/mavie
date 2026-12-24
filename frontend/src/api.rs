//! Calls to the backend.

use gloo_net::http::Request;
use mavie_rules::Screen;

/// Where the browser goes to sign in with Google. It must open in the same window, so
/// that a Home Screen app ends up signed in itself.
pub const LOGIN_URL: &str = "/api/auth/login";

/// Why the backend gave no answer.
#[derive(Clone, Copy, Debug)]
pub enum ApiError {
    /// Nobody is signed in.
    SignedOut,
    /// It could not be reached or gave an unusable answer.
    Unavailable,
}

impl From<gloo_net::Error> for ApiError {
    fn from(_: gloo_net::Error) -> Self {
        Self::Unavailable
    }
}

pub async fn fetch_screen() -> Result<Screen, ApiError> {
    let response = Request::get("/api/screen").send().await?;
    if response.status() == 401 {
        return Err(ApiError::SignedOut);
    }
    Ok(response.json().await?)
}
