use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use uuid::Uuid;

use super::{
    dto::{CreateUserRequest, ListUsersQuery, UpdateUserRequest, UpdateUserStatusRequest},
    model::User,
    repository::UserRepository,
};

use crate::error::AppError;

const MAX_PAGE_SIZE: i64 = 100;
const DEFAULT_PAGE_SIZE: i64 = 20;

#[derive(Clone)]
pub struct UserService {
    repo: UserRepository
}

impl UserService {
    pub fn new(repo: UserRepository) -> Self {
        Self {
            repo
        }
    }

    pub async fn list(&self, q: ListUsersQuery) -> Result<Vec<User>, AppError> {
        let limit = q.limit.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, MAX_PAGE_SIZE);
        let offset = q.offset.unwrap_or(0).max(0);
        Ok(self.repo.list(limit, offset).await?)
    }
    
    pub async fn get(&self, id: Uuid) -> Result<User, AppError> {
        self.repo.find_by_id(id).await?.ok_or(AppError::NotFound)
    }

    pub async fn create(&self, req: CreateUserRequest) -> Result<User, AppError> {
        let email = normalize_email(&req.email)?;
        validate_password(&req.password)?;
        let hash = hash_password(req.password).await?;

        Ok(self.repo.create(&email, &hash).await?)
    }

    pub async fn update(&self, id: Uuid, req: UpdateUserRequest) -> Result<User, AppError> {
        if req.email.is_none() && req.password.is_none() {
            return Err(AppError::Validation("no fields to update".into()));
        }

        let email = req.email.as_deref().map(normalize_email).transpose()?;

        let password_hash = match req.password {
            Some(p) => {
                validate_password(&p)?;
                Some(hash_password(p).await?)
            }
            None => None,
        };

        self.repo
            .update(id, email.as_deref(), password_hash.as_deref())
            .await?
            .ok_or(AppError::NotFound)
    }

    pub async fn update_status(
        &self,
        id: Uuid,
        req: UpdateUserStatusRequest,
    ) -> Result<User, AppError> {
        self.repo
            .update_status(id, req.status)
            .await?
            .ok_or(AppError::NotFound)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        if self.repo.soft_delete(id).await? {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }
}

// ---------- helpers ----------

fn normalize_email(raw: &str) -> Result<String, AppError> {
    let email = raw.trim().to_lowercase();

    let valid = email.len() <= 255
        && matches!(
            email.split_once('@'),
            Some((local, domain))
                if !local.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
        );

    if valid {
        Ok(email)
    } else {
        Err(AppError::Validation("invalid email address".into()))
    }
}

fn validate_password(p: &str) -> Result<(), AppError> {
    // Upper bound prevents huge inputs from turning Argon2 into a DoS vector.
    let len = p.chars().count();
    if (8..=128).contains(&len) {
        Ok(())
    } else {
        Err(AppError::Validation(
            "password must be between 8 and 128 characters".into(),
        ))
    }
}

/// Argon2 is deliberately CPU-heavy; run it off the async runtime threads.
async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
    })
    .await
    .map_err(|e| AppError::Internal(format!("hash task failed: {e}")))?
    .map_err(|e| AppError::Internal(format!("hashing failed: {e}")))
}