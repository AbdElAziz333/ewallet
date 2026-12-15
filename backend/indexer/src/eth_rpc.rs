use std::time::Duration;

use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};

use crate::error::AppError;

#[derive(Clone)]
pub struct EthRpc {
    http: Client,
    url: String,
}

#[derive(Deserialize)]
struct RpcResponse<T> {
    result: Option<T>,
    error: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct BlockHeader {
    pub hash: String,
}

#[derive(Debug, Deserialize)]
pub struct Block {
    pub hash: String,
    pub transactions: Vec<RpcTx>,
}

#[derive(Debug, Deserialize)]
pub struct RpcTx {
    pub hash: String,
    pub from: String,
    pub to: Option<String>,
    pub value: String,
}

impl EthRpc {
    pub fn new(url: String) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("failed to build http client");
        Self { http, url }
    }

    async fn call<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<Option<T>, AppError> {
        let res = self
            .http
            .post(&self.url)
            .json(&json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
            .send()
            .await
            .map_err(|e| AppError::Rpc(e.to_string()))?;

        if !res.status().is_success() {
            return Err(AppError::Rpc(format!("{method}: http {}", res.status())));
        }

        let body: RpcResponse<T> = res.json().await.map_err(|e| AppError::Rpc(e.to_string()))?;

        if let Some(err) = body.error {
            return Err(AppError::Rpc(format!("{method}: {err}")));
        }

        Ok(body.result)
    }

    pub async fn block_number(&self) -> Result<i64, AppError> {
        let hex: String = self
            .call("eth_blockNumber", json!([]))
            .await?
            .ok_or_else(|| AppError::Rpc("empty eth_blockNumber".into()))?;

        i64::from_str_radix(hex.trim_start_matches("0x"), 16).map_err(|e| AppError::Rpc(e.to_string()))
    }

    /// None if the node doesn't have that block (yet).
    pub async fn block_with_txs(&self, number: i64) -> Result<Option<Block>, AppError> {
        self.call("eth_getBlockByNumber", json!([format!("0x{number:x}"), true])).await
    }

    pub async fn block_hash(&self, number: i64) -> Result<Option<String>, AppError> {
        let header: Option<BlockHeader> =
            self.call("eth_getBlockByNumber", json!([format!("0x{number:x}"), false])).await?;

        Ok(header.map(|h| h.hash))
    }
}