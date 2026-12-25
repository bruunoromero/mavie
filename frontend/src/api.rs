//! Calls to the backend. Except for the push setup, every call answers with the screen to
//! show.

use gloo_net::http::{Request, RequestBuilder, Response};
use mavie_rules::{Action, Screen};
use web_sys::{AbortSignal, PushSubscription};

/// Where the browser goes to sign in with Google. It must open in the same window, so
/// that a Home Screen app ends up signed in itself.
pub const LOGIN_URL: &str = "/api/auth/login";

/// On a bad connection a request can hang for a minute; the owner shouldn't wait that long.
const TIMEOUT_MS: u32 = 15_000;

/// Why the backend gave no usable answer.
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

/// The same, and tells that the owner opened the app. Telling it twice is harmless. Also gives
/// whether the backend took it: an older one can't, and any can fail, but the owner gets their
/// screen all the same if possible.
pub async fn open_screen() -> (Result<Screen, ApiError>, bool) {
    let response = match prepare(Request::post("/api/screen")).send().await {
        Ok(response) => response,
        Err(error) => return (Err(error.into()), false),
    };
    let is_told = response.ok();
    match read(response).await {
        Err(ApiError::Failed) => (fetch_screen().await, is_told),
        answer => (answer, is_told),
    }
}

pub async fn send_action(action: &Action) -> Result<Screen, ApiError> {
    let request = prepare(Request::post("/api/actions")).json(action)?;
    read(request.send().await?).await
}

/// The key to subscribe to pushes with.
pub async fn fetch_push_key() -> Result<String, ApiError> {
    let response = prepare(Request::post("/api/push/key")).send().await?;
    Ok(accept(response)?.text().await?)
}

/// Makes this phone the one that gets the pushes.
pub async fn save_subscription(subscription: &PushSubscription) -> Result<(), ApiError> {
    let json = js_sys::JSON::stringify(subscription).map_err(|_| ApiError::Failed)?;
    let request = prepare(Request::post("/api/push/subscription"))
        .header("Content-Type", "application/json")
        .body(json)?;
    accept(request.send().await?)?;
    Ok(())
}

async fn read(response: Response) -> Result<Screen, ApiError> {
    Ok(accept(response)?.json().await?)
}

fn accept(response: Response) -> Result<Response, ApiError> {
    match response.status() {
        200 => Ok(response),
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
