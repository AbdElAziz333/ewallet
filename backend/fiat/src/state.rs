use sqlx::PgPool;

use crate::ledger_client::LedgerClient;

#[derive(Clone)]
pub struct AppState {
    pub postgres: PgPool,
    pub ledger: LedgerClient,
    pub webhook_secret: String,
}