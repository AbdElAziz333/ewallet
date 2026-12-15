//! Deterministic deposit-address derivation. TESTNET ONLY.
//!
//! private_key(i) = HMAC-SHA256(master_secret, "eth-deposit" || i). Nothing secret is stored in the DB,
//! and every key can be re-derived later from MASTER_SECRET + derivation_index (e.g. to sweep funds).
//! This is a simplified stand-in for BIP32. For real money use an HSM/KMS or a proper HD wallet.
use hmac::{Hmac, Mac};
use k256::{elliptic_curve::sec1::ToEncodedPoint, SecretKey};
use sha2::Sha256;
use sha3::{Digest, Keccak256};

use crate::error::AppError;

pub fn derive_eth_address(master_secret: &[u8], index: i64) -> Result<String, AppError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(master_secret)
        .map_err(|e| AppError::Internal(format!("hmac: {e}")))?;
    mac.update(b"eth-deposit");
    mac.update(&index.to_be_bytes());
    let key_bytes = mac.finalize().into_bytes();

    let secret = SecretKey::from_slice(key_bytes.as_slice())
        .map_err(|e| AppError::Internal(format!("invalid derived key: {e}")))?;
    Ok(address_from_secret(&secret))
}

/// Lowercase `0x...` address: last 20 bytes of keccak256(uncompressed public key without the 0x04 prefix).
pub fn address_from_secret(secret: &SecretKey) -> String {
    let point = secret.public_key().to_encoded_point(false);
    let hash = Keccak256::digest(&point.as_bytes()[1..]);
    format!("0x{}", hex::encode(&hash[12..]))
}

/// EIP-55 mixed-case checksum, so wallets can catch typos.
pub fn to_checksum(addr_lower: &str) -> String {
    let hex_part = addr_lower.trim_start_matches("0x");
    let hash = Keccak256::digest(hex_part.as_bytes());
    let mut out = String::from("0x");

    for (i, c) in hex_part.chars().enumerate() {
        let nibble = if i % 2 == 0 { hash[i / 2] >> 4 } else { hash[i / 2] & 0x0f };

        if c.is_ascii_alphabetic() && nibble >= 8 {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push(c);
        }
    }
    
    out
}