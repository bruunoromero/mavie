//! Login, and the guard in front of everything else.
//!
//! Requests are refused unless they carry the owner's session. The only exceptions are
//! the two paths that make up the login itself.

mod cookies;
mod google;
#[cfg(debug_assertions)]
mod local;
mod settings;
mod signing;

use google::Outcome;
use settings::Settings;
use worker::{
    Date, Env, Headers, Method, Request, Response, ResponseBuilder, Result, console_error,
    console_log,
};

const LOGIN_PATH: &str = "/api/auth/login";
const CALLBACK_PATH: &str = "/api/auth/callback";

/// Handles the login, and passes any other request to `app` only for the signed-in owner.
pub async fn protect<App, Answer>(req: Request, env: Env, app: App) -> Result<Response>
where
    App: FnOnce(Request, Env) -> Answer,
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
                return signed_in(&settings);
            }
            let (url, attempt) = google::begin(&settings, &origin(&req)?)?;
            redirect(url.as_str(), &[&attempt])
        }
        // `Welcome` in frontend/src/no_screen.rs reads `?login=`; keep both ends the same.
        (Method::Get, CALLBACK_PATH) => match google::finish(&settings, &req).await {
            Ok(Outcome::Owner) => signed_in(&settings),
            Ok(Outcome::SomeoneElse) => {
                console_log!("Login refused: not the owner's account");
                redirect("/?login=refused", &[&cookies::clear_attempt()])
            }
            Err(reason) => {
                console_error!("Login failed: {reason}");
                redirect("/?login=failed", &[&cookies::clear_attempt()])
            }
        },
        _ => {
            if !cookies::has_session(&settings, &req)? {
                return refuse(401);
            }
            let response = app(req, env).await?;
            // A copy, because headers of a response from a Durable Object are read-only.
            let headers = response.headers().clone();
            headers.set("Cache-Control", "no-store")?;
            headers.append("Set-Cookie", &cookies::new_session(&settings))?;
            Ok(response.with_headers(headers))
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

fn signed_in(settings: &Settings) -> Result<Response> {
    redirect(
        "/",
        &[&cookies::new_session(settings), &cookies::clear_attempt()],
    )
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
