//! Signs in without Google on the developer's own computer, as the Host or as any other account.
//!
//! This module only exists in debug builds, which only `wrangler dev` makes. The secret
//! below is public, so `scripts/build.sh` refuses any other build that contains it.

use super::{settings::Settings, signing::Signer};
use crate::invitations::{self, Account};
use worker::{Env, Request, Result};

/// `scripts/build.sh` searches builds for this text.
const CLIENT_ID: &str = "mavie-local-login";
const HOST: &str = "host@example.com";

/// Replaces the deployment's settings, for requests to this computer only.
pub fn settings(req: &Request) -> Option<Settings> {
    let url = req.url().ok()?;
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")).then(|| Settings {
        client_id: CLIENT_ID.to_owned(),
        client_secret: String::new(),
        host_email: HOST.to_owned(),
        signer: Signer::new(CLIENT_ID),
    })
}

pub fn is_active(settings: &Settings) -> bool {
    settings.client_id == CLIENT_ID
}

/// The one that the login's address asks for, as `?as=ana@example.com`, or else the Host. Its ID is
/// the address too, unless there is `&id=`. With `&invited`, it gets an Invitation
/// first, and with `&unverified`, Google hasn't verified the address.
pub async fn account(req: &Request, env: &Env) -> Result<Account> {
    let url = req.url()?;
    let param = |name| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    let address = param("as").unwrap_or(HOST.to_owned());
    if param("invited").is_some() {
        invitations::invite(env, &invitations::list(req, env)?, &address).await?;
    }
    Ok(Account {
        id: param("id").unwrap_or(address.clone()),
        address,
        is_verified: param("unverified").is_none(),
    })
}
