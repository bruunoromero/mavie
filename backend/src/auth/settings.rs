use super::signing::Signer;
use worker::Env;

/// Enough for a random secret of 32 bytes in any usual encoding.
const MIN_SECRET_LENGTH: usize = 32;

/// What the owner configures at deployment. README.md lists the names.
pub struct Settings {
    pub client_id: String,
    pub client_secret: String,
    pub owner_email: String,
    pub signer: Signer,
}

impl Settings {
    /// Fails with the names of the settings that are missing or unusable.
    pub fn from_env(env: &Env) -> Result<Self, Vec<&'static str>> {
        let mut unusable = Vec::new();
        let mut read = |name, is_usable: fn(&str) -> bool| {
            let value = env
                .secret(name)
                .map(|value| value.to_string().trim().to_owned())
                .unwrap_or_default();
            if !is_usable(&value) {
                unusable.push(name);
            }
            value
        };

        let client_id = read("GOOGLE_CLIENT_ID", |value| !value.is_empty());
        let client_secret = read("GOOGLE_CLIENT_SECRET", |value| !value.is_empty());
        let owner_email = read("OWNER_EMAIL", |value| value.contains('@'));
        let session_secret = read("SESSION_SECRET", |value| value.len() >= MIN_SECRET_LENGTH);

        if unusable.is_empty() {
            Ok(Self {
                client_id,
                client_secret,
                owner_email,
                signer: Signer::new(&session_secret),
            })
        } else {
            Err(unusable)
        }
    }

    pub fn is_owner(&self, email: &str) -> bool {
        self.owner_email.eq_ignore_ascii_case(email)
    }
}
