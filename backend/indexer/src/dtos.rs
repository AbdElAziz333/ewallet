use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    models::{DepositAddress, DetectedDeposit},
    wallet,
};

#[derive(Debug, Serialize)]
pub struct AddressResponse {
    pub chain_name: String,
    pub currency_code: &'static str,
    /// EIP-55 checksummed
    pub address: String,
}

impl From<DepositAddress> for AddressResponse {
    fn from(a: DepositAddress) -> Self {
        Self {
            chain_name: a.chain_name,
            currency_code: crate::state::CURRENCY_ETH,
            address: wallet::to_checksum(&a.address),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CryptoDepositResponse {
    pub id: Uuid,
    pub chain_name: String,
    pub tx_hash: String,
    pub block_number: i64,
    pub sender_address: String,
    pub recipient_address: String,
    pub currency_code: String,
    pub amount: BigDecimal,
    /// DETECTED -> CONFIRMED -> CREDITED (or REORGED)
    pub status: String,
    pub confirmations: i32,
    pub required_confirmations: i64,
    pub created_at: DateTime<Utc>,
}

impl CryptoDepositResponse {
    pub fn new(d: DetectedDeposit, required_confirmations: i64) -> Self {
        Self {
            id: d.id,
            chain_name: d.chain_name,
            tx_hash: d.tx_hash,
            block_number: d.block_number,
            sender_address: d.sender_address,
            recipient_address: wallet::to_checksum(&d.recipient_address),
            currency_code: d.currency_code,
            amount: d.amount,
            status: d.status,
            confirmations: d.confirmations,
            required_confirmations,
            created_at: d.created_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListDepositsQuery {
    pub limit: Option<i64>,
    pub before: Option<DateTime<Utc>>,
}