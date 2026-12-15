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
            // error: no method named `json` found for struct `RequestBuilder` in the current scope
            // method not found in `RequestBuilder`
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

    async fn account_id(&self, user_id: Uuid, currency: &str, account_type: Option<&str>) -> Result<Uuid, AppError> {
        Ok(self
            .post(
                "/internal/accounts",
                json!({ "user_id": user_id, "currency_code": currency, "account_type": account_type }),
            )
            .await?
            .id)
    }

    /// Credit the user's wallet, debit the system liquidity account.
    /// `reference` makes it idempotent: calling twice with the same value posts only once.
    pub async fn credit_deposit(
        &self,
        reference: &str,
        description: &str,
        user_id: Uuid,
        currency: &str,
        amount: &BigDecimal,
    ) -> Result<Uuid, AppError> {
        let user_account = self.account_id(user_id, currency, None).await?;
        let liquidity = self.account_id(Uuid::nil(), currency, Some("LIQUIDITY")).await?;
        let amount = amount.to_string();

        Ok(self
            .post(
                "/internal/transactions",
                json!({
                    "reference_id": reference,
                    "description": description,
                    "entries": [
                        { "account_id": liquidity, "amount": amount, "entry_type": "DEBIT" },
                        { "account_id": user_account, "amount": amount, "entry_type": "CREDIT" },
                    ],
                }),
            )
            .await?
            .id)
    }
}