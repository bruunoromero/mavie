//! The Cloudflare Worker around the rules library. It makes no product decisions.
//!
//! Only `/api/*` reaches this code; Cloudflare serves the frontend's files itself
//! (see `[assets]` in `wrangler.toml`). Once [`auth`] has let a request through, it goes
//! to the owner's Durable Object, in [`object`]. Who has one is up to [`invitations`].

mod auth;
#[cfg(debug_assertions)]
mod debug;
mod declarative;
mod invitations;
mod object;
mod push;
mod usage;

use auth::Caller;
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use object::ErasedBy;
use serde::{Serialize, de::DeserializeOwned};
use worker::{Context, Env, Method, Request, RequestInit, Response, Result, Stub, event};

/// For the Host alone. Everything else is asked of the owner's own object.
const INVITATIONS_PATH: &str = "/api/invitations";
const ACCOUNT_PATH: &str = "/api/account";

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    auth::protect(req, env, async |req, env: Env, caller: Caller| {
        // The other paths of an object are for the backend itself.
        if !req.path().starts_with("/api/") {
            return Response::error("Not found", 404);
        }
        if req.path() == INVITATIONS_PATH {
            return invitations::answer(req, &env, caller).await;
        }
        let object = caller.object;
        if req.path() == ACCOUNT_PATH && req.method() == Method::Delete {
            return delete_account(&req, &env, &object).await;
        }
        #[cfg(debug_assertions)]
        if req.path() == debug::ERASE_PATH {
            object::erase(&env, &object, ErasedBy::Host).await?;
            return Response::from_json(&());
        }
        object::of(&env, &object)?.fetch_with_request(req).await
    })
    .await
}

/// Erases all that the owner stored, ends their Invitation and signs them out. Twice is as good as
/// once, also if only the first half worked before.
async fn delete_account(req: &Request, env: &Env, object: &str) -> Result<Response> {
    object::erase(env, object, ErasedBy::Owner).await?;
    invitations::forget(&invitations::list(req, env)?, object).await?;
    auth::signed_out()
}

/// Asks a Durable Object something, for the backend itself. What is asked stays out of the
/// address, because addresses get into logs.
async fn ask<Answer: DeserializeOwned>(
    object: &Stub,
    path: &str,
    question: &impl Serialize,
) -> Result<Answer> {
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(serde_json::to_string(question)?.into()));
    let request = Request::new_with_init(&format!("https://object{path}"), &init)?;
    let mut answer = object.fetch_with_request(request).await?;
    match answer.status_code() {
        200 => answer.json().await,
        status => Err(format!("{path} got status {status}").into()),
    }
}

/// 32 random bytes, which nobody can guess, for an address or a cookie.
fn random_text() -> Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}
