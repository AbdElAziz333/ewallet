use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::models::{EntryType, Transaction};

// FromRow here because these are read models (joins), not table rows.
#[derive(Debug, Serialize, FromRow)]
pub struct AccountResponse {
    pub id: Uuid,
    pub currency_code: String,
    pub account_type: String,
    pub status: String,
    pub balance: BigDecimal,
}

#[derive(Debug, Deserialize)]
pub struct CreateAccountRequest {
    pub user_id: Uuid,
    pub currency_code: String,
}

#[derive(Debug, Deserialize)]
pub struct TransferRequest {
    pub to_user_id: Uuid,
    pub currency_code: String,
    pub amount: BigDecimal,
}

#[derive(Debug, Deserialize)]
pub struct EntryRequest {
    pub account_id: Uuid,
    pub amount: BigDecimal,
    pub entry_type: EntryType,
}

#[derive(Debug, Deserialize)]
pub struct PostTransactionRequest {
    pub reference_id: String,
    pub description: Option<String>,
    pub entries: Vec<EntryRequest>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct EntryResponse {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub account_id: Uuid,
    pub amount: BigDecimal,
    pub entry_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub id: Uuid,
    pub reference_id: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<Transaction> for TransactionResponse {
    fn from(t: Transaction) -> Self {
        Self {
            id: t.id,
            reference_id: t.reference_id,
            description: t.description,
            status: t.status,
            created_at: t.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListEntriesQuery {
    pub limit: Option<i64>,
    /// cursor: only entries older than this timestamp
    pub before: Option<DateTime<Utc>>,
}