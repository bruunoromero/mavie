//! Calls to the backend. Every call answers with the screen to show.

use gloo_net::http::{Request, RequestBuilder, Response};
use mavie_rules::{Action, Screen};
use web_sys::AbortSignal;

/// Where the browser goes to sign in with Google. It must open in the same window, so
/// that a Home Screen app ends up signed in itself.
pub const LOGIN_URL: &str = "/api/auth/login";

/// On a bad connection a request can hang for a minute; the owner shouldn't wait that long.
const TIMEOUT_MS: u32 = 15_000;

/// Why the backend gave no screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ApiError {
    /// Nobody is signed in.
    SignedOut,
    /// No answer came back. The request may still have arrived.
    Offline,
    /// The answer was unusable.
    Failed,
}

impl From<gloo_net::Error> for ApiError {
    fn from(error: gloo_net::Error) -> Self {
        match error {
            gloo_net::Error::JsError(_) => Self::Offline,
            _ => Self::Failed,
        }
    }
}

pub async fn fetch_screen() -> Result<Screen, ApiError> {
    read(prepare(Request::get("/api/screen")).send().await?).await
}

pub async fn send_action(action: Action) -> Result<Screen, ApiError> {
    let request = prepare(Request::post("/api/actions")).json(&action)?;
    read(request.send().await?).await
}

async fn read(response: Response) -> Result<Screen, ApiError> {
    match response.status() {
        200 => Ok(response.json().await?),
        401 => Err(ApiError::SignedOut),
        _ => Err(ApiError::Failed),
    }
}

/// Limits the wait, and tells the backend where the phone is, so that days follow it.
fn prepare(request: RequestBuilder) -> RequestBuilder {
    let options = js_sys::Intl::DateTimeFormat::default().resolved_options();
    let time_zone = js_sys::Reflect::get(&options, &"timeZone".into())
        .ok()
        .and_then(|name| name.as_string())
        .unwrap_or_default();
    request
        .abort_signal(Some(&AbortSignal::timeout_with_u32(TIMEOUT_MS)))
        .header("Time-Zone", &time_zone)
}
