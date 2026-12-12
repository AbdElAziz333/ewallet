use axum::http::{header::AUTHORIZATION, HeaderMap};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::GatewayError;

#[derive(Deserialize)]
struct Claims {
    /// the user's UUID; `exp` is checked by the library
    sub: String,
}

/// Verifies HS256 access tokens issued by the auth service (shared secret).
#[derive(Clone)]
pub struct Jwt {
    key: DecodingKey,
    validation: Validation,
}

impl Jwt {
    pub fn new(secret: &str) -> Self {
        let mut validation = Validation::new(Algorithm::HS256); // pins the algorithm: no "alg: none" tricks
        validation.set_required_spec_claims(&["exp", "sub"]);
        Self { key: DecodingKey::from_secret(secret.as_bytes()), validation }
    }

    /// Returns the user id from `Authorization: Bearer <jwt>`.
    pub fn authenticate(&self, headers: &HeaderMap) -> Result<Uuid, GatewayError> {
        let token = headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(GatewayError::Unauthorized("missing bearer token"))?;

        let data = decode::<Claims>(token, &self.key, &self.validation)
            .map_err(|_| GatewayError::Unauthorized("invalid or expired token"))?;

        Uuid::parse_str(&data.claims.sub).map_err(|_| GatewayError::Unauthorized("invalid token subject"))
    }
}