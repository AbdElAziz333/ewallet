use std::path::Path;

use axum::{Router};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
 
use crate::{config::Config, state::AppState};

mod config;
mod error;
mod extractors;
mod handlers;
mod models;
mod repositories;
mod routes;
mod services;
mod state;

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
        postgres: pg
    };

    let app = Router::new()
    .merge(handlers::routes(state));

    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, app).await?;
    Ok(())
}