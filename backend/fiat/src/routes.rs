use axum::{
    routing::{get, post},
    Router,
};

use crate::{handlers, state::AppState};

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        // public: gateway verifies the JWT and sets X-User-Id
        .route("/fiat/deposits", post(handlers::create_deposit).get(handlers::list_deposits))
        // webhook: no JWT, verified by HMAC signature instead
        .route("/webhooks/mock", post(handlers::mock_webhook))
        .with_state(state)
}