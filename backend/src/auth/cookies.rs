//! The session, and the short-lived cookie that ties a login to the browser that began it.
//!
//! `__Host-` makes browsers insist on `Secure`, and keeps other `workers.dev` addresses
//! from setting these cookies. `SameSite` is `Lax` because Google's redirect back to the
//! app has to carry the login cookie.

use super::{
    settings::Settings,
    signing::{Purpose, Signer},
};
use worker::{Date, Request, Result};

const SESSION: &str = "__Host-mavie-session";
const ATTEMPT: &str = "__Host-mavie-login";

/// Counted from the last use. Browsers don't keep a cookie much longer than this.
const SESSION_SECONDS: u64 = 365 * 24 * 60 * 60;
const ATTEMPT_SECONDS: u64 = 10 * 60;

pub fn new_session(settings: &Settings) -> String {
    let expiry = (now() + SESSION_SECONDS).to_string();
    let signature = settings
        .signer
        .sign(Purpose::Session, &session_message(settings, &expiry));
    set(SESSION, &format!("{expiry}.{signature}"), SESSION_SECONDS)
}

pub fn has_session(settings: &Settings, req: &Request) -> Result<bool> {
    Ok(get(req, SESSION)?.is_some_and(|session| {
        session.split_once('.').is_some_and(|(expiry, signature)| {
            settings.signer.verify(
                Purpose::Session,
                &session_message(settings, expiry),
                signature,
            ) && is_future(expiry)
        })
    }))
}

/// Includes the owner, so that configuring another account ends the old one's sessions.
fn session_message(settings: &Settings, expiry: &str) -> String {
    format!("{expiry}.{}", settings.owner_email)
}

/// `seed` is the random value the login's other secrets are derived from.
pub fn new_attempt(signer: &Signer, seed: &str) -> String {
    let message = format!("{seed}.{}", now() + ATTEMPT_SECONDS);
    let signature = signer.sign(Purpose::LoginAttempt, &message);
    set(ATTEMPT, &format!("{message}.{signature}"), ATTEMPT_SECONDS)
}

/// The seed of the login this browser began, if it is still valid.
pub fn attempt_seed(signer: &Signer, req: &Request) -> Result<Option<String>> {
    Ok(get(req, ATTEMPT)?.and_then(|attempt| {
        let (message, signature) = attempt.rsplit_once('.')?;
        let (seed, expiry) = message.split_once('.')?;
        (signer.verify(Purpose::LoginAttempt, message, signature) && is_future(expiry))
            .then(|| seed.to_owned())
    }))
}

pub fn clear_attempt() -> String {
    set(ATTEMPT, "", 0)
}

pub fn now() -> u64 {
    Date::now().as_millis() / 1000
}

fn is_future(expiry: &str) -> bool {
    expiry.parse::<u64>().is_ok_and(|expiry| expiry > now())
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
