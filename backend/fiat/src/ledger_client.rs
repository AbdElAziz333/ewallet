//! HTTP client for the ledger's internal API.
use std::time::Duration;

use bigdecimal::BigDecimal;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::AppError;

#[derive(Clone)]
pub struct LedgerClient {
    http: reqwest::Client,
    base_url: String,
    token: String,
}

#[derive(Deserialize)]
struct IdResponse {
    id: Uuid,
}

impl LedgerClient {
    pub fn new(base_url: String, token: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("failed to build http client");
        Self { http, base_url, token }
    }

    async fn post(&self, path: &str, body: serde_json::Value) -> Result<IdResponse, AppError> {
        let res = self
            .http
            .post(format!("{}{}", self.base_url, path))
            .header("x-internal-token", &self.token)
            .json(&body)
            .send()
            .await?;

        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(AppError::Upstream(format!("ledger {path} returned {status}: {text}")));
        }
        Ok(res.json::<IdResponse>().await?)
    }

    /// `account_type = None` means the user's wallet. The system accounts belong to the nil user id.
    async fn account_id(&self, user_id: Uuid, currency: &str, account_type: Option<&str>) -> Result<Uuid, AppError> {
        let res = self
            .post(
                "/internal/accounts",
                json!({ "user_id": user_id, "currency_code": currency, "account_type": account_type }),
            )
            .await?;
        Ok(res.id)
    }

    /// Credit the user's wallet, debit the system liquidity account.
    /// `reference` makes it idempotent: calling twice with the same value posts only once.
    /// Returns the ledger transaction id.
    pub async fn credit_deposit(
        &self,
        reference: &str,
        user_id: Uuid,
        currency: &str,
        amount: &BigDecimal,
    ) -> Result<Uuid, AppError> {
        let user_account = self.account_id(user_id, currency, None).await?;
        let liquidity = self.account_id(Uuid::nil(), currency, Some("LIQUIDITY")).await?;
        let amount = amount.to_string();

        let tx = self
            .post(
                "/internal/transactions",
                json!({
                    "reference_id": reference,
                    "description": "Fiat deposit",
                    "entries": [
                        { "account_id": liquidity,    "amount": amount, "entry_type": "DEBIT" },
                        { "account_id": user_account, "amount": amount, "entry_type": "CREDIT" },
                    ],
                }),
            )
            .await?;
        Ok(tx.id)
    }
}