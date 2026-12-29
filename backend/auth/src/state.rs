use sqlx::PgPool;

use crate::{service::AuthService};

#[derive(Clone)]
pub struct AppState {
    pub postgres: PgPool,
    pub auth_service: AuthService,
}