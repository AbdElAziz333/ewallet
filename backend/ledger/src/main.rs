use axum::{Router, response::IntoResponse, routing::get};
use sqlx::postgres::PgPoolOptions;
 
use crate::{config::Config, state::AppState};

mod config;
mod dtos;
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
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let config = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.postgres.url)
        .await?;

    let state = AppState { pool };
    let app = routes::app(state);

    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, app).await?;
    Ok(())
}