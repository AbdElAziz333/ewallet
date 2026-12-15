use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;

use crate::{config::Config, eth_rpc::EthRpc, ledger_client::LedgerClient, state::AppState};

mod config;
mod dtos;
mod error;
mod eth_rpc;
mod extractors;
mod handlers;
mod ledger_client;
mod models;
mod poller;
mod repositories;
mod routes;
mod services;
mod state;
mod wallet;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let config = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.postgres.url)
        .await?;

    let state = AppState {
        pool,
        rpc: EthRpc::new(config.eth_rpc_url.clone()),
        ledger: LedgerClient::new(config.ledger_url.clone(), config.internal_token.clone()),
        master_secret: Arc::new(config.master_secret.clone().into_bytes()),
        confirmations: config.confirmations,
        poll_interval_secs: config.poll_interval_secs,
        start_block: config.start_block,
    };

    // background worker runs next to the HTTP server
    tokio::spawn(poller::run(state.clone()));

    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, routes::app(state)).await?;
    Ok(())
}