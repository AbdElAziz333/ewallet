use std::path::Path;

use axum::{routing::get, Router};

use crate::{auth::Jwt, config::Config, proxy::ProxyState};

mod auth;
mod config;
mod error;
mod proxy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if Path::new("backend/.env").exists() {
        dotenvy::from_path("backend/.env").ok();
    }

    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let config = Config::from_env();

    let state = ProxyState {
        client: config.client.clone(),
        routes: config.routes.clone(),
        jwt: Jwt::new(&config.jwt_secret),
    };

    let app = Router::new()
        .route("/health", get(|| async { "service up" }))
        // everything else goes through the routing table
        .fallback(proxy::proxy_handler)
        .with_state(state);

    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("{} listening on {addr}", config.server.name);
    axum::serve(listener, app).await?;
    Ok(())
}