use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::{extractors::require_internal_token, handlers, state::AppState};

pub fn app(state: AppState) -> Router {
    let public = Router::new()
        .route("/health", get(handlers::health))
        .route("/currencies", get(handlers::list_currencies))
        .route("/accounts", get(handlers::list_accounts))
        .route("/accounts/{id}/entries", get(handlers::list_entries))
        .route("/transfers", post(handlers::create_transfer));

    let internal = Router::new()
        .route("/internal/transactions", post(handlers::post_transaction))
        .route("/internal/accounts", post(handlers::get_or_create_account))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_internal_token));

    Router::new().merge(public).merge(internal).with_state(state)
}