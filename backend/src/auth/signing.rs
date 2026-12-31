use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// What a signature is for. One made for a purpose is never valid for another.
#[derive(Clone, Copy)]
pub enum Purpose {
    Session,
    OwnerMark,
    LoginAttempt,
    State,
    Nonce,
    PkceVerifier,
}

impl Purpose {
    fn label(self) -> &'static str {
        match self {
            Self::Session => "mavie/session/v2",
            Self::OwnerMark => "mavie/owner-mark/v1",
            Self::LoginAttempt => "mavie/login-attempt/v1",
            Self::State => "mavie/state/v1",
            Self::Nonce => "mavie/nonce/v1",
            Self::PkceVerifier => "mavie/pkce-verifier/v1",
        }
    }
}

/// Signs with the session secret, using HMAC-SHA256.
pub struct Signer(Hmac<Sha256>);

impl Signer {
    pub fn new(secret: &str) -> Self {
        Self(Hmac::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length"))
    }

    pub fn sign(&self, purpose: Purpose, message: &str) -> String {
        BASE64_URL_SAFE_NO_PAD.encode(self.mac(purpose, message).finalize().into_bytes())
    }

    /// Takes the same time wherever the signatures differ.
    pub fn verify(&self, purpose: Purpose, message: &str, signature: &str) -> bool {
        BASE64_URL_SAFE_NO_PAD
            .decode(signature)
            .is_ok_and(|signature| self.mac(purpose, message).verify_slice(&signature).is_ok())
    }

    fn mac(&self, purpose: Purpose, message: &str) -> Hmac<Sha256> {
        let mut mac = self.0.clone();
        mac.update(purpose.label().as_bytes());
        mac.update(&[0]);
        mac.update(message.as_bytes());
        mac
    }
}
