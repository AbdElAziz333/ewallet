use std::{path::Path, sync::Arc};

use axum::Router;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::{config::Config, eth_rpc::EthRpc, ledger_client::LedgerClient, state::AppState};

mod config;
mod error;
mod eth_rpc;
mod extractors;
mod handlers;
mod ledger_client;
mod models;
mod poller;
mod repositories;
mod services;
mod state;
mod wallet;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if Path::new("backend/.env").exists() {
        dotenvy::from_path("backend/.env").ok();
    }
    
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let config = Config::from_env();

    let connect_opts = PgConnectOptions::new()
    .host(&config.postgres.host)
    .port(config.postgres.port)
    .username(&config.postgres.user)
    .password(&config.postgres.password)
    .database(&config.postgres.db)
    .ssl_mode(sqlx::postgres::PgSslMode::Disable); // or Prefer / Require / VerifyFull

    let pg = PgPoolOptions::new()
    .max_connections(10)
    .connect_with(connect_opts)
    .await?;

    let state = AppState {
        postgres: pg,
        rpc: EthRpc::new(config.eth_rpc_url.clone()),
        ledger: LedgerClient::new(config.ledger_url.clone(), config.internal_token.clone()),
        master_secret: Arc::new(config.master_secret.clone().into_bytes()),
        confirmations: config.confirmations,
        poll_interval_secs: config.poll_interval_secs,
        start_block: config.start_block,
    };

    let app = Router::new()
        .merge(handlers::routes())
        .with_state(state.clone());

    // background worker runs next to the HTTP server
    tokio::spawn(poller::run(state.clone()));

    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, app).await?;
    Ok(())
}