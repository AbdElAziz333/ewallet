use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

pub const USER_WALLET: &str = "USER_WALLET";

#[derive(Debug, Serialize, FromRow)]
pub struct Currency {
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub decimals: i32,
    pub is_active: bool,
}

#[derive(Debug, FromRow)]
pub struct Account {
    pub id: Uuid,
    pub user_id: Uuid,
    pub currency_code: String,
    pub account_type: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub struct Transaction {
    pub id: Uuid,
    pub reference_id: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum EntryType {
    Debit,
    Credit,
}

impl EntryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryType::Debit => "DEBIT",
            EntryType::Credit => "CREDIT",
        }
    }
}

/// An account row joined with its balance and currency, locked FOR UPDATE.
#[derive(Debug, FromRow)]
pub struct LockedAccount {
    pub id: Uuid,
    pub currency_code: String,
    pub account_type: String,
    pub status: String,
    pub decimals: i32,
    pub balance: BigDecimal,
}