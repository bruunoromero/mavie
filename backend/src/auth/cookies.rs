//! The session, the short-lived cookie that ties a login to the browser that began it, and the one
//! that tells the app which address was refused.
//!
//! `__Host-` makes browsers insist on `Secure`, and keeps other `workers.dev` addresses
//! from setting these cookies. `SameSite` is `Lax` because Google's redirect back to the
//! app has to carry the login cookie.

use super::{
    now,
    signing::{Purpose, Signer},
};
use worker::{Request, Result, js_sys::encode_uri_component};

const SESSION: &str = "__Host-mavie-session";
const ATTEMPT: &str = "__Host-mavie-login";

/// Counted from the last use. Browsers don't keep a cookie much longer than this.
const SESSION_SECONDS: u64 = 365 * 24 * 60 * 60;
/// A late answer to one owner can come after the next has signed in, and a new session in it would
/// bring the first one back. So hardly any answer has one.
const RENEWED_AFTER_SECONDS: u64 = 24 * 60 * 60;
const ATTEMPT_SECONDS: u64 = 10 * 60;

/// `refused_address` in frontend/src/no_screen.rs reads it; keep both ends the same.
const REFUSED: &str = "__Host-mavie-refused";
const REFUSED_SECONDS: u64 = 10 * 60;

/// Names the owner's object, which is where every request with it goes.
pub fn new_session(signer: &Signer, object: &str) -> String {
    let message = format!("{object}.{}", now() + SESSION_SECONDS);
    let signature = signer.sign(Purpose::Session, &message);
    set(SESSION, &format!("{message}.{signature}"), SESSION_SECONDS)
}

pub fn clear_session() -> String {
    set(SESSION, "", 0)
}

pub struct Session {
    /// The name of the owner's object.
    pub object: String,
    /// Whether it is to be renewed.
    pub is_due: bool,
}

/// `None` unless it is valid. Whether that owner is still there is up to the object.
pub fn session(signer: &Signer, req: &Request) -> Result<Option<Session>> {
    let session = signed(signer, req, SESSION, Purpose::Session)?;
    Ok(session.map(|(object, expiry)| Session {
        object,
        is_due: expiry < now() + SESSION_SECONDS - RENEWED_AFTER_SECONDS,
    }))
}

/// `seed` is the random value the login's other secrets are derived from.
pub fn new_attempt(signer: &Signer, seed: &str) -> String {
    let message = format!("{seed}.{}", now() + ATTEMPT_SECONDS);
    let signature = signer.sign(Purpose::LoginAttempt, &message);
    set(ATTEMPT, &format!("{message}.{signature}"), ATTEMPT_SECONDS)
}

/// The seed of the login this browser began, if it is still valid.
pub fn attempt_seed(signer: &Signer, req: &Request) -> Result<Option<String>> {
    Ok(signed(signer, req, ATTEMPT, Purpose::LoginAttempt)?.map(|(seed, _)| seed))
}

/// The value and the expiry of a cookie of the form `value.expiry.signature`, if it is signed and
/// not over.
fn signed(
    signer: &Signer,
    req: &Request,
    name: &str,
    purpose: Purpose,
) -> Result<Option<(String, u64)>> {
    Ok(get(req, name)?.and_then(|cookie| {
        let (message, signature) = cookie.rsplit_once('.')?;
        let (value, expiry) = message.split_once('.')?;
        let is_signed = signer.verify(purpose, message, signature);
        let expiry = expiry.parse().ok().filter(|it| is_signed && *it > now())?;
        Some((value.to_owned(), expiry))
    }))
}

/// Tells the app which address was refused, because that belongs neither in the page's address
/// nor in a log. The only cookie that the app itself can read.
pub fn refused(address: &str) -> String {
    let address = encode_uri_component(address);
    format!("{REFUSED}={address}; Path=/; Max-Age={REFUSED_SECONDS}; Secure; SameSite=Lax")
}

pub fn clear_attempt() -> String {
    set(ATTEMPT, "", 0)
}

fn set(name: &str, value: &str, max_age: u64) -> String {
    format!("{name}={value}; Path=/; Max-Age={max_age}; Secure; HttpOnly; SameSite=Lax")
}

fn get(req: &Request, name: &str) -> Result<Option<String>> {
    Ok(req.headers().get("Cookie")?.and_then(|cookies| {
        cookies
            .split(';')
            .filter_map(|cookie| cookie.trim().split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_owned())
    }))
}
