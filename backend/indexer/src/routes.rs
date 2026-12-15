use axum::{routing::get, Router};

use crate::{handlers, state::AppState};

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/crypto/address", get(handlers::get_address))
        .route("/crypto/deposits", get(handlers::list_deposits))
        .with_state(state)
}