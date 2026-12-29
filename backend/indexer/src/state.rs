use std::sync::Arc;

use sqlx::PgPool;

use crate::{eth_rpc::EthRpc, ledger_client::LedgerClient};

pub const CHAIN_ETHEREUM: &str = "ETHEREUM";
pub const CURRENCY_ETH: &str = "ETH";

#[derive(Clone)]
pub struct AppState {
    pub postgres: PgPool,
    pub rpc: EthRpc,
    pub ledger: LedgerClient,
    pub master_secret: Arc<Vec<u8>>,
    pub confirmations: i64,
    pub poll_interval_secs: u64,
    pub start_block: Option<i64>,
}