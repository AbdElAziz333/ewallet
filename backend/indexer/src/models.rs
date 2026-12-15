use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub struct DepositAddress {
    pub id: Uuid,
    pub user_id: Uuid,
    pub chain_name: String,
    pub address: String,
    pub derivation_index: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct DetectedDeposit {
    pub id: Uuid,
    pub chain_name: String,
    pub tx_hash: String,
    pub log_index: i32,
    pub block_number: i64,
    pub block_hash: String,
    pub user_id: Uuid,
    pub sender_address: String,
    pub recipient_address: String,
    pub currency_code: String,
    pub amount: BigDecimal,
    pub status: String,
    pub confirmations: i32,
    pub ledger_tx_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}