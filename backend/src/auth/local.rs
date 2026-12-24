//! Signs in without Google on the developer's own computer.
//!
//! This module only exists in debug builds, which only `wrangler dev` makes. The secret
//! below is public, so `scripts/build.sh` refuses any other build that contains it.

use super::{settings::Settings, signing::Signer};
use worker::Request;

/// `scripts/build.sh` searches builds for this text.
const CLIENT_ID: &str = "mavie-local-login";

/// Replaces the deployment's settings, for requests to this computer only.
pub fn settings(req: &Request) -> Option<Settings> {
    let url = req.url().ok()?;
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")).then(|| Settings {
        client_id: CLIENT_ID.to_owned(),
        client_secret: String::new(),
        owner_email: "owner@example.com".to_owned(),
        signer: Signer::new(CLIENT_ID),
    })
}

pub fn is_active(settings: &Settings) -> bool {
    settings.client_id == CLIENT_ID
}
