//! HMAC-SHA256 webhook signature check (same idea as Stripe's signed webhooks).
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// `signature_hex` = hex(HMAC_SHA256(secret, raw_body)). Comparison is constant-time.
pub fn verify(secret: &str, body: &[u8], signature_hex: &str) -> bool {
    let Ok(sig) = hex::decode(signature_hex.trim()) else {
        return false;
    };
    
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };

    mac.update(body);
    mac.verify_slice(&sig).is_ok()
}