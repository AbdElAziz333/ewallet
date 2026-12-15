use axum::{Router, response::IntoResponse, routing::get};
use sqlx::{postgres::PgPoolOptions};
 
use crate::{config::Config};

mod auth;
mod user;
mod config;
mod error;
 
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let config = Config::from_env();

    let pg = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.postgres.url)
        .await?;

    let user_service = user::service::UserService::new(user::repository::UserRepository::new(pg));
    let app = Router::new()
        .route("/health", get(health_handler))
        .merge(user::handler::routes().with_state(user_service));
 
    let addr = format!("0.0.0.0:{}", config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("{} listening on {addr}", config.server.name);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_handler() -> impl IntoResponse {
    "service up"
}