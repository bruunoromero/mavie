//! Google sign-in: OAuth 2.0 authorization code flow with PKCE, and OpenID Connect.

use super::{
    CALLBACK_PATH, cookies, origin,
    settings::Settings,
    signing::{Purpose, Signer},
};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use worker::{Fetch, Headers, Method, Request, RequestInit, RequestRedirect, Result, Url};

const AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// Google documents both.
const ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];

pub enum Outcome {
    Owner,
    SomeoneElse,
}

/// Returns where to send the browser, and the cookie it must bring back.
pub fn begin(settings: &Settings, origin: &str) -> Result<(Url, String)> {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).map_err(|error| error.to_string())?;
    let seed = BASE64_URL_SAFE_NO_PAD.encode(seed);
    let signer = &settings.signer;

    let challenge =
        BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(signer.sign(Purpose::PkceVerifier, &seed)));
    let url = Url::parse_with_params(
        AUTHORIZE_URL,
        [
            ("client_id", settings.client_id.as_str()),
            ("redirect_uri", &format!("{origin}{CALLBACK_PATH}")),
            ("response_type", "code"),
            ("scope", "openid email"),
            ("state", &signer.sign(Purpose::State, &seed)),
            ("nonce", &signer.sign(Purpose::Nonce, &seed)),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
            // Lets someone who was refused choose another account.
            ("prompt", "select_account"),
        ],
    )?;
    Ok((url, cookies::new_attempt(signer, &seed)))
}

/// Checks Google's redirect back to the app. Errors never contain secrets or addresses.
pub async fn finish(settings: &Settings, req: &Request) -> Result<Outcome> {
    let signer = &settings.signer;
    let seed = cookies::attempt_seed(signer, req)?.ok_or("no login was begun in this browser")?;

    let url = req.url()?;
    let param = |name| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    };
    let state = param("state").unwrap_or(Cow::Borrowed(""));
    if !signer.verify(Purpose::State, &seed, &state) {
        return Err("the state does not match".into());
    }
    let code = param("code").ok_or("Google returned no code")?;

    let id_token = exchange(settings, &origin(req)?, &code, &seed).await?;
    let claims = Claims::decode(&id_token).ok_or("the ID token is unreadable")?;
    claims.check(settings, signer, &seed)?;

    let is_owner = claims.email_verified
        && claims
            .email
            .as_deref()
            .is_some_and(|email| settings.is_owner(email));
    Ok(if is_owner {
        Outcome::Owner
    } else {
        Outcome::SomeoneElse
    })
}

/// Trades the code for an ID token.
async fn exchange(settings: &Settings, origin: &str, code: &str, seed: &str) -> Result<String> {
    #[derive(Deserialize)]
    struct Tokens {
        id_token: String,
    }

    // Only builds the form's encoding; this address is never requested.
    let form = Url::parse_with_params(
        TOKEN_URL,
        [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", settings.client_id.as_str()),
            ("client_secret", settings.client_secret.as_str()),
            ("redirect_uri", &format!("{origin}{CALLBACK_PATH}")),
            (
                "code_verifier",
                &settings.signer.sign(Purpose::PkceVerifier, seed),
            ),
        ],
    )?;
    let headers = Headers::new();
    headers.set("Content-Type", "application/x-www-form-urlencoded")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_redirect(RequestRedirect::Manual)
        .with_body(form.query().map(Into::into));

    let mut response = Fetch::Request(Request::new_with_init(TOKEN_URL, &init)?)
        .send()
        .await?;
    if response.status_code() != 200 {
        return Err(format!("the token request got status {}", response.status_code()).into());
    }
    let tokens: Tokens = serde_json::from_slice(&response.bytes().await?)
        .map_err(|_| "the token response is unreadable")?;
    Ok(tokens.id_token)
}

/// What the ID token says. Its signature is not checked: it comes straight from Google
/// over TLS, which OpenID Connect Core 3.1.3.7 accepts instead, and never through the
/// browser. A token from anywhere else must not be read this way.
#[derive(Deserialize)]
struct Claims {
    iss: String,
    aud: String,
    azp: Option<String>,
    exp: u64,
    nonce: Option<String>,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
}

impl Claims {
    fn decode(id_token: &str) -> Option<Self> {
        let mut parts = id_token.split('.');
        let (Some(_), Some(payload), Some(_), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return None;
        };
        serde_json::from_slice(&BASE64_URL_SAFE_NO_PAD.decode(payload).ok()?).ok()
    }

    /// The token was issued by Google, to this app, for this login, and is still valid.
    fn check(&self, settings: &Settings, signer: &Signer, seed: &str) -> Result<()> {
        let is_client = |id: &str| id == settings.client_id;
        let problem = if !ISSUERS.contains(&self.iss.as_str()) {
            "issuer"
        } else if !is_client(&self.aud) || !self.azp.as_deref().is_none_or(is_client) {
            "audience"
        } else if self.exp <= cookies::now() {
            "expiry"
        } else if !signer.verify(Purpose::Nonce, seed, self.nonce.as_deref().unwrap_or("")) {
            "nonce"
        } else {
            return Ok(());
        };
        Err(format!("the ID token has a wrong {problem}").into())
    }
}
