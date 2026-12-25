//! Keeps the owner's push subscription and the server's key, and sends pushes.
//!
//! One phone gets the pushes: the one that last opened the app with notifications on.
//! Both entries are apart from the rules' state, and must stay readable by later versions.

use crate::declarative::declarative;
use base64::{Engine, prelude::BASE64_STANDARD};
use mavie_push::{OneTime, ServerKey, Subscription, UnusableKey};
use mavie_rules::{Push, SubscriptionFingerprint};
use serde::{Deserialize, Serialize};
use std::fmt;
use worker::{
    AbortSignal, Date, Error, Fetch, Headers, Method, Request, RequestInit, RequestRedirect,
    Result, Storage, Url, js_sys::Uint8Array, web_sys,
};

const PHONE: &str = "push_phone";
/// The private half never leaves this module, nor reaches a log.
const SERVER_KEY: &str = "push_server_key";

/// Shorter than the app waits, so that it hears about a push service that hangs.
const TIMEOUT_MS: u32 = 10_000;
/// Push services accept at most a day.
const SIGNATURE_LASTS_SECS: u64 = 12 * 60 * 60;

#[derive(Serialize, Deserialize)]
struct Phone {
    subscription: Subscription,
    /// The app's address when it last gave the subscription, which it does each time it opens.
    /// It tells the push service who sends, and a tapped push what to open.
    app: String,
}

/// Why a push did not get to the push service.
#[derive(Debug)]
pub enum NotSent {
    /// No phone has allowed notifications yet.
    NoPhone,
    /// The push service no longer knows the subscription, so nothing sent to it can arrive.
    Gone(SubscriptionFingerprint),
    Failed(String),
}

impl fmt::Display for NotSent {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoPhone => f.write_str("no phone has allowed notifications"),
            Self::Gone(_) => f.write_str("the subscription is gone"),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl From<Error> for NotSent {
    fn from(error: Error) -> Self {
        Self::Failed(error.to_string())
    }
}

/// What the phone needs to subscribe. The first call makes the key.
pub async fn public_key(storage: &Storage) -> Result<String> {
    Ok(server_key(storage).await?.public())
}

/// Replaces the phone that gets the pushes. Returns `None` if the subscription is unusable.
pub async fn save_subscription(
    storage: &Storage,
    subscription: Subscription,
    app: String,
) -> Result<Option<SubscriptionFingerprint>> {
    if push_service(&subscription).is_none() || !subscription.is_usable() {
        return Ok(None);
    }
    let saved = SubscriptionFingerprint(subscription.fingerprint());
    let phone = Phone { subscription, app };
    storage.put(PHONE, serde_json::to_string(&phone)?).await?;
    Ok(Some(saved))
}

/// Succeeds once the push service has taken the push. That doesn't mean it arrived.
pub async fn send(storage: &Storage, push: &Push) -> Result<(), NotSent> {
    let phone: Option<String> = storage.get(PHONE).await?;
    let phone: Phone = match phone {
        Some(json) => serde_json::from_str(&json).map_err(Error::from)?,
        None => return Err(NotSent::NoPhone),
    };
    let service = push_service(&phone.subscription)
        .ok_or_else(|| NotSent::Failed("unknown push service".to_owned()))?;

    let one_time = OneTime {
        private_key: random()?,
        salt: random()?,
    };
    let declarative = push
        .is_declarative()
        .then(|| declarative(push, &phone.app))
        .flatten();
    let message = match declarative {
        Some(message) => message,
        None => serde_json::to_vec(push).map_err(Error::from)?,
    };
    let body = phone
        .subscription
        .encrypt(&message, &one_time)
        .map_err(unusable)?;
    let expires = Date::now().as_millis() / 1000 + SIGNATURE_LASTS_SECS;
    let authorization = server_key(storage).await?.authorization(
        &service.origin().ascii_serialization(),
        &phone.app,
        expires,
    );

    let headers = Headers::new();
    headers.set("Authorization", &authorization)?;
    headers.set("Content-Encoding", "aes128gcm")?;
    headers.set("Content-Type", "application/octet-stream")?;
    headers.set("TTL", &push.useful_for.as_secs().to_string())?;
    // A push is about now, so it must also reach a phone that is saving power.
    headers.set("Urgency", "high")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_redirect(RequestRedirect::Manual)
        .with_body(Some(Uint8Array::from(body.as_slice()).into()));

    let request = Request::new_with_init(service.as_str(), &init)?;
    let timeout = AbortSignal::from(web_sys::AbortSignal::timeout_with_u32(TIMEOUT_MS));
    let mut answer = Fetch::Request(request).send_with_signal(&timeout).await?;
    match answer.status_code() {
        200..300 => Ok(()),
        404 | 410 => Err(NotSent::Gone(SubscriptionFingerprint(
            phone.subscription.fingerprint(),
        ))),
        status => {
            // Push services say why, for example `{"reason":"BadJwtToken"}`.
            let why: String = answer.text().await?.chars().take(200).collect();
            Err(NotSent::Failed(format!("status {status}: {why}")))
        }
    }
}

/// The subscription's address, if it belongs to a push service browsers use. Anything
/// else must not get requests from here.
fn push_service(subscription: &Subscription) -> Option<Url> {
    let url = Url::parse(&subscription.endpoint).ok()?;
    // Lets a fake push service on the same computer stand in for the real ones.
    #[cfg(debug_assertions)]
    if url.host_str() == Some("localhost") {
        return Some(url);
    }
    let host = url.host_str()?;
    let is_known = host.ends_with(".push.apple.com") // iPhone and Safari
        || host == "fcm.googleapis.com" // Chrome
        || host == "updates.push.services.mozilla.com"; // Firefox
    (is_known && url.scheme() == "https" && url.port().is_none()).then_some(url)
}

/// A subscription only works with the key it was made for, so the key is made once and
/// then kept.
async fn server_key(storage: &Storage) -> Result<ServerKey> {
    if let Some(stored) = storage.get::<String>(SERVER_KEY).await? {
        let bytes = BASE64_STANDARD
            .decode(stored)
            .map_err(|_| "the stored push key is unreadable")?;
        return ServerKey::from_bytes(&bytes).map_err(unusable);
    }
    let bytes: [u8; 32] = random()?;
    let key = ServerKey::from_bytes(&bytes).map_err(unusable)?;
    storage
        .put(SERVER_KEY, BASE64_STANDARD.encode(bytes))
        .await?;
    Ok(key)
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(bytes)
}

fn unusable(_: UnusableKey) -> Error {
    "a push key is unusable".into()
}
