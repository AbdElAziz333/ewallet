use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

pub const PROVIDER_MOCK: &str = "MOCK_BANK";
pub const STATUS_PENDING: &str = "PENDING";

#[derive(Debug, FromRow)]
pub struct FiatTransaction {
    pub id: Uuid,
    pub user_id: Uuid,
    pub provider: String,
    pub external_provider_id: String,
    pub idempotency_key: String,
    pub amount: BigDecimal,
    pub currency_code: String,
    pub status: String,
    pub ledger_tx_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}