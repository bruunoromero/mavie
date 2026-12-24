//! The Cloudflare Worker around the rules library. It makes no product decisions.
//!
//! Only `/api/*` reaches this code; Cloudflare serves the frontend's files itself
//! (see `[assets]` in `wrangler.toml`). Once [`auth`] has let a request through, it goes
//! to the one Durable Object, in [`object`].

mod auth;
mod object;
mod push;

use worker::{Context, Env, Request, Response, Result, event};

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    auth::protect(req, env, async |req, env: Env| {
        env.durable_object("MAVIE")?
            .get_by_name("mavie")?
            .fetch_with_request(req)
            .await
    })
    .await
}
