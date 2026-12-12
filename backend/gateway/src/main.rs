use axum::{routing::get, Router};

use crate::{auth::Jwt, config::Config, proxy::ProxyState};

mod auth;
mod config;
mod error;
mod proxy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("gateway listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}