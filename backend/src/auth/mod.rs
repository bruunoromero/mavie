//! Login, and the guard in front of everything else.
//!
//! Requests are refused unless they carry a session. It names the owner's object, and nothing else
//! in a request has a say in which one it reaches. The only exceptions are the two paths that make
//! up the login itself.

mod cookies;
mod google;
#[cfg(debug_assertions)]
mod local;
mod settings;
mod signing;

use crate::invitations::{self, Account};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use cookies::Session;
use settings::Settings;
use sha2::{Digest, Sha256};
use worker::{
    Date, Env, Headers, Method, Request, Response, ResponseBuilder, Result, Stub, console_error,
    console_log,
};

const LOGIN_PATH: &str = "/api/auth/login";
const CALLBACK_PATH: &str = "/api/auth/callback";

/// Tells the app whose data it is given, and the backend whose data the phone keeps. `prepare` and
/// `accept` in frontend/src/api.rs have the other end; keep both the same.
const OWNER_MARK_HEADER: &str = "Owner-Mark";

/// Whose session a request carries.
pub struct Caller {
    /// The name of the owner's object.
    pub object: String,
    /// The address of the Host at this moment, to tell whether that is who asks. The session
    /// doesn't say.
    pub host_address: String,
}

/// Handles the login, and passes any other request to `app` only with a valid session, together
/// with whose it is.
pub async fn protect<App, Answer>(req: Request, env: Env, app: App) -> Result<Response>
where
    App: FnOnce(Request, Env, Caller) -> Answer,
    Answer: Future<Output = Result<Response>>,
{
    let settings = Settings::from_env(&env);
    #[cfg(debug_assertions)]
    let settings = settings.or_else(|unusable| local::settings(&req).ok_or(unusable));
    let settings = match settings {
        Ok(settings) => settings,
        Err(unusable) => {
            console_error!("Missing or unusable settings: {}", unusable.join(", "));
            return refuse(500);
        }
    };

    if !is_same_origin_or_read(&req)? {
        return refuse(403);
    }

    match (req.method(), req.path().as_str()) {
        (Method::Get, LOGIN_PATH) => {
            #[cfg(debug_assertions)]
            if local::is_active(&settings) {
                let account = local::account(&req, &env).await?;
                return enter(&settings, &env, &invitations::list(&req, &env)?, account).await;
            }
            let (url, attempt) = google::begin(&settings, &origin(&req)?)?;
            redirect(url.as_str(), &[&attempt])
        }
        // `SignIn` in frontend/src/no_screen.rs reads `?login=`; keep both ends the same.
        (Method::Get, CALLBACK_PATH) => {
            let entered = async {
                let account = google::finish(&settings, &req).await?;
                enter(&settings, &env, &invitations::list(&req, &env)?, account).await
            };
            entered.await.or_else(|reason| {
                console_error!("Login failed: {reason}");
                redirect("/?login=failed", &[&cookies::clear_attempt()])
            })
        }
        _ => {
            let Some(Session { object, is_due }) = cookies::session(&settings.signer, &req)? else {
                return refuse(401);
            };
            // Another owner signed in since. What the phone sends may be of the one before, so none
            // of it gets any further, and the app empties the phone.
            let mark = owner_mark(&object);
            let kept = req.headers().get(OWNER_MARK_HEADER)?;
            if kept.is_some_and(|kept| kept != mark) {
                return refuse(409);
            }
            let renewed = is_due.then(|| cookies::new_session(&settings.signer, &object));
            let caller = Caller {
                object,
                host_address: settings.host_email,
            };
            let response = app(req, env, caller).await?;
            // There is no such owner, or no longer, and so their session isn't renewed.
            if let status @ (401 | 410) = response.status_code() {
                return refuse(status);
            }
            // A copy, because headers of a response from a Durable Object are read-only.
            let headers = response.headers().clone();
            headers.set("Cache-Control", "no-store")?;
            headers.set(OWNER_MARK_HEADER, &mark)?;
            // Unless it is over by now (`signed_out`).
            if let Some(session) = renewed
                && !headers.has("Set-Cookie")?
            {
                headers.append("Set-Cookie", &session)?;
            }
            Ok(response.with_headers(headers))
        }
    }
}

/// Worked out from the name of the owner's object, which is random and too long to be guessed from
/// it. It doesn't depend on the session secret: with a new one, the same owner still finds what
/// their phone keeps.
fn owner_mark(object: &str) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(Sha256::digest(format!("mavie/owner-mark/v2\0{object}")))
}

/// The answer to whoever just deleted their account.
pub fn signed_out() -> Result<Response> {
    Ok(ResponseBuilder::new()
        .with_header("Set-Cookie", &cookies::clear_session())?
        .empty())
}

/// Signs the account in if it may, and otherwise tells the app which one it was.
async fn enter(settings: &Settings, env: &Env, list: &Stub, account: Account) -> Result<Response> {
    let attempt = cookies::clear_attempt();
    let is_host = settings.is_host(&account);
    let refused = cookies::refused(&account.address);
    match invitations::admit(env, list, account, is_host).await? {
        Some(object) => {
            let session = cookies::new_session(&settings.signer, &object);
            redirect("/", &[&session, &attempt])
        }
        None => {
            console_log!("Login refused: the account has no Invitation");
            redirect("/?login=refused", &[&refused, &attempt])
        }
    }
}

/// Browsers always name the origin when a page sends anything but a read, so a request
/// from another site, or one that doesn't say, is not from the app.
fn is_same_origin_or_read(req: &Request) -> Result<bool> {
    Ok(matches!(req.method(), Method::Get | Method::Head)
        || req.headers().get("Origin")? == Some(origin(req)?))
}

fn origin(req: &Request) -> Result<String> {
    Ok(req.url()?.origin().ascii_serialization())
}

fn redirect(location: &str, cookies: &[&str]) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Location", location)?;
    headers.set("Cache-Control", "no-store")?;
    for cookie in cookies {
        headers.append("Set-Cookie", cookie)?;
    }
    Ok(ResponseBuilder::new()
        .with_status(302)
        .with_headers(headers)
        .empty())
}

/// In seconds since 1970, as cookies and ID tokens count.
fn now() -> u64 {
    Date::now().as_millis() / 1000
}

/// The status is the whole answer: no data, and no hint about what exists.
fn refuse(status: u16) -> Result<Response> {
    Ok(ResponseBuilder::new()
        .with_status(status)
        .with_header("Cache-Control", "no-store")?
        .empty())
}
