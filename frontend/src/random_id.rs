//! Ids for what the owner makes on this phone.

/// Up to 53 bits, which is all that a JavaScript number, and so any id of the rules, may have.
pub fn random_id() -> u64 {
    (js_sys::Math::random() * (1_u64 << 53) as f64) as u64
}
