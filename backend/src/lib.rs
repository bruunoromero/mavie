//! The Cloudflare Worker around the rules library. It makes no product decisions.
//!
//! Only `/api/*` reaches this code; Cloudflare serves the frontend's files itself
//! (see `[assets]` in `wrangler.toml`).

use worker::{Context, Env, Request, Response, Result, Router, event};

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    Router::new()
        .get("/api/screen", |_, _| {
            Response::from_json(&mavie_rules::screen())
        })
        .run(req, env)
        .await
}
