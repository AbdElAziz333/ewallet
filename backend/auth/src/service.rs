use argon2::{
    Argon2, PasswordHasher, password_hash::{PasswordHash, PasswordVerifier, SaltString, rand_core::OsRng},
};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use uuid::Uuid;

use crate::{config::JwtConfig, jwt::Claims, model::{AuthResponse, LoginRequest, SignupRequest, TokenPair, UserDto, UserStatus}};
use crate::repository::AuthRepository;
use crate::error::AppError;

#[derive(Clone)]
pub struct AuthService {
    repo: AuthRepository,
    jwt_config: JwtConfig,
}

impl AuthService {
    pub fn new(repo: AuthRepository, jwt_config: JwtConfig) -> Self {
        Self {
            repo,
            jwt_config,
        }
    }

    pub async fn get_current(&self, user_id: Uuid) -> Result<UserDto, AppError> {
        let user = self
            .repo
            .find_by_id(user_id)
            .await?
            .ok_or(AppError::NotFound)?;

        Ok(UserDto::from(user))
    }

    pub async fn signup(&self, req: SignupRequest) -> Result<AuthResponse, AppError> {
        let email = req.email.trim().to_lowercase();

        if self.repo.find_by_email(&email).await?.is_some() {
            return Err(AppError::Validation("email already exists".into()));
        }

        let password_hash = tokio::task::spawn_blocking({
            let password = req.password;
            
            move || -> Result<String, AppError> {
                let salt = SaltString::generate(&mut OsRng);
                let hash = Argon2::default()
                    .hash_password(password.as_bytes(), &salt)
                    .map_err(|e| AppError::Internal(format!("password hash failed: {e}")))?;
                Ok(hash.to_string())
            }
        })
        .await
        .map_err(|e| AppError::Internal(format!("hash task failed: {e}")))??;

        let user = self
            .repo
            .insert(&email, &password_hash, UserStatus::Active)
            .await?;

        let access_token = self.sign_token(user.id, self.jwt_config.access_token_ttl)?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer",
            expires_in: self.jwt_config.access_token_ttl,
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, AppError> {
        let email = req.email.trim().to_lowercase();
        let user = self
            .repo
            .find_by_email(&email)
            .await?
            .ok_or_else(|| AppError::Validation("invalid email or password".into()))?;

        if user.status != UserStatus::Active {
            return Err(AppError::Validation("account is not active".into()));
        }

        tokio::task::spawn_blocking({
            let hash = user.password_hash;
            let password = req.password;
            move || -> Result<(), AppError> {
                let parsed = PasswordHash::new(&hash)
                    .map_err(|e| AppError::Internal(format!("invalid hash: {e}")))?;
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .map_err(|_| AppError::Validation("invalid email or password".into()))
            }
        })
        .await
        .map_err(|e| AppError::Internal(format!("verify task failed: {e}")))??;

        let access_token = self.sign_token(user.id, self.jwt_config.access_token_ttl)?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer",
            expires_in: self.jwt_config.access_token_ttl,
        })
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<TokenPair, AppError> {
        let token_data = decode::<Claims>(
            refresh_token,
            &DecodingKey::from_secret(self.jwt_config.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Validation("invalid or expired refresh token".into()))?;

        let user_id = token_data.claims.sub;
        let user = self
            .repo
            .find_by_id(user_id)
            .await?
            .ok_or(AppError::NotFound)?;

        if user.status != UserStatus::Active {
            return Err(AppError::Validation("account is not active".into()));
        }

        let access_token = self.sign_token(user.id, self.jwt_config.access_token_ttl)?;
        let new_refresh_token = self.sign_token(user.id, self.jwt_config.refresh_token_ttl)?;

        Ok(TokenPair {
            access_token,
            refresh_token: new_refresh_token,
            token_type: "Bearer",
            expires_in: self.jwt_config.access_token_ttl,
        })
    }

    pub async fn logout(&self, _refresh_token: &str) -> Result<(), AppError> {
        // Stateless JWTs cannot be revoked without a DB/Redis denylist or stored refresh-token sessions.
        Ok(())
    }

    fn sign_token(&self, user_id: Uuid, ttl_secs: i64) -> Result<String, AppError> {
        let claims = Claims::new(user_id, ttl_secs);
        
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_config.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(format!("jwt encode failed: {e}")))
    }
}