use sqlx::postgres::PgPoolOptions;
 
use crate::{config::Config, ledger_client::LedgerClient, state::AppState};
 
mod config;
mod error;
mod state;
mod routes;
mod dtos;
mod models;
mod repositories;
mod services;
mod extractors;
mod ledger_client;
mod signature;
mod handlers;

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
        ledger: LedgerClient::new(config.ledger_url.clone(), config.internal_token.clone()),
        webhook_secret: config.webhook_secret.clone(),
    };
 
    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, routes::app(state)).await?;
    Ok(())
}