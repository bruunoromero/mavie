//! Calls to the backend. Every call answers with the screen to show.

use gloo_net::http::{Request, RequestBuilder, Response};
use mavie_rules::{Action, Screen};
use web_sys::AbortSignal;

/// On a bad connection a request can hang for a minute; the owner shouldn't wait that long.
const TIMEOUT_MS: u32 = 15_000;

/// Why there is no screen to show.
#[derive(Clone, Copy, Debug)]
pub enum Unavailable {
    /// No answer came back. The request may still have arrived.
    Offline,
    /// The backend gave an unusable answer.
    Failed,
}

impl From<gloo_net::Error> for Unavailable {
    fn from(error: gloo_net::Error) -> Self {
        match error {
            gloo_net::Error::JsError(_) => Self::Offline,
            _ => Self::Failed,
        }
    }
}

pub async fn fetch_screen() -> Result<Screen, Unavailable> {
    read(prepare(Request::get("/api/screen")).send().await?).await
}

pub async fn send_action(action: Action) -> Result<Screen, Unavailable> {
    let request = prepare(Request::post("/api/actions")).json(&action)?;
    read(request.send().await?).await
}

async fn read(response: Response) -> Result<Screen, Unavailable> {
    if !response.ok() {
        return Err(Unavailable::Failed);
    }
    Ok(response.json().await?)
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
