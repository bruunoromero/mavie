//! Calls to the backend. Every call answers with the screen to show.

use gloo_net::http::{Request, RequestBuilder, Response};
use mavie_rules::{Action, Screen};

/// Where the browser goes to sign in with Google. It must open in the same window, so
/// that a Home Screen app ends up signed in itself.
pub const LOGIN_URL: &str = "/api/auth/login";

/// Why the backend gave no screen.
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
    read(with_time_zone(Request::get("/api/screen")).send().await?).await
}

pub async fn send_action(action: Action) -> Result<Screen, ApiError> {
    let request = with_time_zone(Request::post("/api/actions")).json(&action)?;
    read(request.send().await?).await
}

async fn read(response: Response) -> Result<Screen, ApiError> {
    match response.status() {
        200 => Ok(response.json().await?),
        401 => Err(ApiError::SignedOut),
        _ => Err(ApiError::Unavailable),
    }
}

/// Tells the backend where the phone is, so that days follow it.
fn with_time_zone(request: RequestBuilder) -> RequestBuilder {
    let options = js_sys::Intl::DateTimeFormat::default().resolved_options();
    let time_zone = js_sys::Reflect::get(&options, &"timeZone".into())
        .ok()
        .and_then(|name| name.as_string())
        .unwrap_or_default();
    request.header("Time-Zone", &time_zone)
}
