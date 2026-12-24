//! Standard Web Push in plain Rust: what to send, but not the sending itself.
//!
//! Messages are encrypted for one phone (RFC 8291) and requests are signed with the
//! server's key (VAPID, RFC 8292). Like the rules, this knows nothing about Cloudflare,
//! and time and random bytes are passed in.

use aes_gcm::{Aes128Gcm, KeyInit, aead::Aead};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use hkdf::Hkdf;
use p256::{
    PublicKey, SecretKey, ecdh,
    ecdsa::{Signature, SigningKey, signature::Signer},
    elliptic_curve::sec1::ToSec1Point,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

/// The only record holds the whole message, so any size above it will do.
const RECORD_SIZE: u32 = 4096;
/// Marks the end of the last record (RFC 8188).
const LAST_RECORD: u8 = 2;

/// Where to send pushes for one phone, as browsers write it in JSON.
///
/// The endpoint is a secret: whoever knows it can address the phone.
#[derive(Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub endpoint: String,
    keys: Keys,
}

#[derive(Clone, Serialize, Deserialize)]
struct Keys {
    p256dh: String,
    auth: String,
}

/// The phone's keys, or random bytes, that can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnusableKey;

/// Fresh random bytes for one message. Using them twice breaks the encryption.
pub struct OneTime {
    pub private_key: [u8; 32],
    pub salt: [u8; 16],
}

impl Subscription {
    /// Whether messages can be encrypted for it.
    pub fn is_usable(&self) -> bool {
        self.decode().is_ok()
    }

    /// Differs for each new subscription, even one with the same endpoint, and gives
    /// nothing of it away.
    pub fn fingerprint(&self) -> u64 {
        let parts = [&self.endpoint, &self.keys.p256dh, &self.keys.auth];
        let hash = Sha256::digest(parts.map(String::as_str).join("\n"));
        u64::from_be_bytes(hash[..8].try_into().expect("a hash has 32 bytes"))
    }

    /// Gives the body of a push, in the `aes128gcm` content encoding. Push services
    /// only have to accept bodies up to 4096 bytes, 103 of them for the encryption.
    pub fn encrypt(&self, message: &[u8], one_time: &OneTime) -> Result<Vec<u8>, UnusableKey> {
        let (phone, auth) = self.decode()?;
        let ours = SecretKey::from_slice(&one_time.private_key).map_err(|_| UnusableKey)?;
        let our_public = uncompressed(&ours.public_key());
        let shared = ecdh::diffie_hellman(ours.to_nonzero_scalar(), phone.as_affine());

        let info = [b"WebPush: info\0", &*uncompressed(&phone), &our_public].concat();
        let key_material: [u8; 32] = derive(&auth, shared.raw_secret_bytes(), &info);
        let key: [u8; 16] = derive(
            &one_time.salt,
            &key_material,
            b"Content-Encoding: aes128gcm\0",
        );
        let nonce: [u8; 12] = derive(&one_time.salt, &key_material, b"Content-Encoding: nonce\0");

        let record = [message, &[LAST_RECORD]].concat();
        let encrypted = Aes128Gcm::new(&key.into())
            .encrypt(&nonce.into(), record.as_slice())
            .expect("a push is far below the limit of AES-GCM");

        Ok([
            &one_time.salt,
            &RECORD_SIZE.to_be_bytes()[..],
            &[our_public.len() as u8],
            &our_public,
            &encrypted,
        ]
        .concat())
    }

    fn decode(&self) -> Result<(PublicKey, [u8; 16]), UnusableKey> {
        // Browsers leave the padding out, but it does no harm.
        let decode = |key: &str| BASE64_URL_SAFE_NO_PAD.decode(key.trim_end_matches('='));
        let phone = decode(&self.keys.p256dh).map_err(|_| UnusableKey)?;
        let phone = PublicKey::from_sec1_bytes(&phone).map_err(|_| UnusableKey)?;
        let auth = decode(&self.keys.auth).map_err(|_| UnusableKey)?;
        Ok((phone, auth.try_into().map_err(|_| UnusableKey)?))
    }
}

/// Proves to push services that pushes come from the server the phone subscribed to.
/// A subscription only works with the key it was made for, so it must never change.
pub struct ServerKey(SigningKey);

impl ServerKey {
    /// Takes a stored key, or random bytes for a new one.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, UnusableKey> {
        SigningKey::from_slice(bytes)
            .map(Self)
            .map_err(|_| UnusableKey)
    }

    /// The public half, as browsers take it in `applicationServerKey`.
    pub fn public(&self) -> String {
        let public = self.0.verifying_key().to_sec1_point(false);
        BASE64_URL_SAFE_NO_PAD.encode(public.as_bytes())
    }

    /// Gives the `Authorization` header for one push service.
    ///
    /// `contact` is an `https:` or `mailto:` address for its operator. `expires` is in
    /// seconds since 1970 and at most a day away.
    pub fn authorization(&self, push_service_origin: &str, contact: &str, expires: u64) -> String {
        let header = json!({ "typ": "JWT", "alg": "ES256" });
        let claims = json!({ "aud": push_service_origin, "exp": expires, "sub": contact });
        let encode = |part: &[u8]| BASE64_URL_SAFE_NO_PAD.encode(part);
        let signed = format!(
            "{}.{}",
            encode(header.to_string().as_bytes()),
            encode(claims.to_string().as_bytes())
        );
        let signature: Signature = self.0.sign(signed.as_bytes());
        let signature = encode(&signature.to_bytes());
        format!("vapid t={signed}.{signature}, k={}", self.public())
    }
}

fn uncompressed(key: &PublicKey) -> Vec<u8> {
    key.to_sec1_point(false).as_bytes().to_vec()
}

fn derive<const N: usize>(salt: &[u8], secret: &[u8], info: &[u8]) -> [u8; N] {
    let mut derived = [0; N];
    Hkdf::<Sha256>::new(Some(salt), secret)
        .expand(info, &mut derived)
        .expect("HKDF gives far more than a key");
    derived
}
