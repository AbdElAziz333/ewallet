use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Deserialize)]
pub struct CreateDepositRequest {
    pub amount: BigDecimal,
    pub currency_code: String,
}

#[derive(Debug, Serialize)]
pub struct DepositResponse {
    pub id: Uuid,
    /// what the frontend would hand to the provider's SDK (like a Stripe PaymentIntent id)
    pub external_provider_id: String,
    pub amount: BigDecimal,
    pub currency_code: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<FiatTransaction> for DepositResponse {
    fn from(t: FiatTransaction) -> Self {
        Self {
            id: t.id,
            external_provider_id: t.external_provider_id,
            amount: t.amount,
            currency_code: t.currency_code,
            status: t.status,
            created_at: t.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListDepositsQuery {
    pub limit: Option<i64>,
    /// cursor: only deposits older than this timestamp
    pub before: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WebhookStatus {
    Succeeded,
    Failed,
}

/// Body the mock provider sends. Note it carries no amount: we trust our own record, not the webhook.
#[derive(Debug, Deserialize)]
pub struct MockWebhookEvent {
    pub external_provider_id: String,
    pub status: WebhookStatus,
}