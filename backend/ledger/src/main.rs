use axum::{Router, response::IntoResponse, routing::get};
 
use crate::{config::Config};
 
mod config;
 
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let config = Config::from_env();
 
    let mut app = Router::new()
    .route("/health", get(health_handler));
 
    let addr = format!("127.0.0.1:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("ledger listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_handler() -> impl IntoResponse {
    "service up"
}