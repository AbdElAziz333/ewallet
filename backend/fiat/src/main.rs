use std::path::Path;

use axum::Router;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
 
use crate::{config::Config, ledger_client::LedgerClient, state::AppState};
 
mod config;
mod error;
mod state;
mod models;
mod repositories;
mod services;
mod extractors;
mod ledger_client;
mod signature;
mod handlers;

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
        ledger: LedgerClient::new(config.ledger_url.clone(), config.internal_token.clone()),
        webhook_secret: config.webhook_secret.clone(),
    };

    let app = Router::new()
        .merge(handlers::routes())
        .with_state(state);
 
    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, app).await?;
    Ok(())
}