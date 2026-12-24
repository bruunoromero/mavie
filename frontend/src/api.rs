//! Calls to the backend. Every call answers with the screen to show.

use gloo_net::http::{Request, RequestBuilder, Response};
use mavie_rules::{Action, Screen};

/// The backend could not be reached or gave an unusable answer.
#[derive(Clone, Copy, Debug)]
pub struct Unavailable;

impl From<gloo_net::Error> for Unavailable {
    fn from(_: gloo_net::Error) -> Self {
        Self
    }
}

pub async fn fetch_screen() -> Result<Screen, Unavailable> {
    read(with_time_zone(Request::get("/api/screen")).send().await?).await
}

pub async fn send_action(action: Action) -> Result<Screen, Unavailable> {
    let request = with_time_zone(Request::post("/api/actions")).json(&action)?;
    read(request.send().await?).await
}

async fn read(response: Response) -> Result<Screen, Unavailable> {
    if !response.ok() {
        return Err(Unavailable);
    }
    Ok(response.json().await?)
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
