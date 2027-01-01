//! Calls to the backend. Except for the push setup, every call answers with the screen to
//! show.

use crate::storage;
use gloo_net::http::{Request, RequestBuilder, Response};
use js_sys::Promise;
use leptos::prelude::window;
use mavie_rules::{Action, HostAction, Invitation, Screen};
use std::future::pending;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortSignal, PushSubscription};

/// Where the browser goes to sign in with Google. It must open in the same window, so
/// that a Home Screen app ends up signed in itself.
pub const LOGIN_URL: &str = "/api/auth/login";

/// On a bad connection a request can hang for a minute; the owner shouldn't wait that long.
const TIMEOUT_MS: u32 = 15_000;

/// Tells the backend whose page this is, for which storage.rs has the value. Only that owner gets
/// anything through. `protect` in backend/src/auth/mod.rs has the other end; keep both the same.
const OWNER_MARK: &str = "Owner-Mark";

/// How long to wait before the second try of [`send`]. The browser needs a few milliseconds.
const PAUSE_MS: i32 = 300;

/// Why the backend gave no usable answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ApiError {
    /// Nobody is signed in. What the phone keeps waits until the same owner is back.
    SignedOut,
    /// The owner who is signed in was erased.
    Gone,
    /// The phone keeps what an owner left who isn't the one that is signed in.
    AnotherOwner,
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
    read(send(|| prepare(Request::get("/api/screen")).build()).await?).await
}

/// The same, and tells that the owner opened the app. Telling it twice is harmless. Also gives
/// whether the backend took it: that can fail, but the owner gets their screen all the same if
/// possible.
pub async fn open_screen() -> (Result<Screen, ApiError>, bool) {
    let response = match send(|| prepare(Request::post("/api/screen")).build()).await {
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
    let request = || prepare(Request::post("/api/actions")).json(action);
    let response = match action {
        // The screen that follows tells whether the others were saved, and they can be taken again.
        // What was typed here is gone with its field, often because a push was tapped.
        Action::Set(_) => send(request).await?,
        _ => send_once(request()?).await?,
    };
    read(response).await
}

/// The key to subscribe to pushes with.
pub async fn fetch_push_key() -> Result<String, ApiError> {
    let response = send(|| prepare(Request::post("/api/push/key")).build()).await?;
    Ok(accept(response)?.text().await?)
}

/// Makes this phone the one that gets the pushes.
pub async fn save_subscription(subscription: &PushSubscription) -> Result<(), ApiError> {
    let json = js_sys::JSON::stringify(subscription).map_err(|_| ApiError::Failed)?;
    let request = || {
        prepare(Request::post("/api/push/subscription"))
            .header("Content-Type", "application/json")
            .body(&json)
    };
    accept(send(request).await?)?;
    Ok(())
}

/// Erases all that the owner stored, and signs them out.
pub async fn delete_account() -> Result<(), ApiError> {
    accept(send(|| prepare(Request::delete("/api/account")).build()).await?)?;
    Ok(())
}

/// Whom the Host invited. `None` if the owner isn't the Host.
pub async fn fetch_invitations() -> Result<Option<Vec<Invitation>>, ApiError> {
    read_invitations(send(|| prepare(Request::get("/api/invitations")).build()).await?).await
}

/// The same, after `action`.
pub async fn send_host_action(action: &HostAction) -> Result<Option<Vec<Invitation>>, ApiError> {
    let request = || prepare(Request::post("/api/invitations")).json(action);
    read_invitations(send(request).await?).await
}

async fn read_invitations(response: Response) -> Result<Option<Vec<Invitation>>, ApiError> {
    if response.status() == 403 {
        return Ok(None);
    }
    Ok(Some(accept(response)?.json().await?))
}

/// Sends a request that may arrive twice.
///
/// Safari cuts off all that runs when it begins to load the address of a tapped push, also if
/// the app then opens the page itself. So the connection only gets the blame after a second try.
async fn send(
    request: impl Fn() -> Result<Request, gloo_net::Error>,
) -> Result<Response, gloo_net::Error> {
    match send_once(request()?).await {
        // Unlike one that took too long.
        Err(gloo_net::Error::JsError(error))
            if error.name == "TypeError" && window().navigator().on_line() =>
        {
            pause().await;
            send_once(request()?).await
        }
        answer => answer,
    }
}

/// Nothing goes out any more once the app leaves the phone, and no answer comes either: the page is
/// about to go.
async fn send_once(request: Request) -> Result<Response, gloo_net::Error> {
    if storage::is_leaving() {
        pending::<()>().await;
    }
    request.send().await
}

async fn pause() {
    let over = Promise::new(&mut |resolve, _| {
        _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, PAUSE_MS);
    });
    _ = JsFuture::from(over).await;
}

async fn read(response: Response) -> Result<Screen, ApiError> {
    Ok(accept(response)?.json().await?)
}

fn accept(response: Response) -> Result<Response, ApiError> {
    match response.status() {
        200 => match response.headers().get(OWNER_MARK) {
            Some(mark) if !storage::is_for_owner(&mark) => Err(ApiError::AnotherOwner),
            _ => Ok(response),
        },
        401 => Err(ApiError::SignedOut),
        409 => Err(ApiError::AnotherOwner),
        410 => Err(ApiError::Gone),
        _ => Err(ApiError::Failed),
    }
}

/// Limits the wait, and tells the backend where the phone is, so that days follow it, and whose
/// page this is.
fn prepare(request: RequestBuilder) -> RequestBuilder {
    let options = js_sys::Intl::DateTimeFormat::default().resolved_options();
    let time_zone = js_sys::Reflect::get(&options, &"timeZone".into())
        .ok()
        .and_then(|name| name.as_string())
        .unwrap_or_default();
    let request = request
        .abort_signal(Some(&AbortSignal::timeout_with_u32(TIMEOUT_MS)))
        .header("Time-Zone", &time_zone);
    match storage::owner_mark() {
        Some(mark) => request.header(OWNER_MARK, &mark),
        None => request,
    }
}
