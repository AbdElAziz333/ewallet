use axum::{
    Json, Router, extract::{Query, State}, routing::get,
};

use crate::{
    models::*, error::AppError, extractors::UserId, repositories as repo, services, state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/crypto/address", get(get_address))
        .route("/crypto/deposits", get(list_deposits))
}

pub async fn health() -> &'static str {
    "service up"
}

pub async fn get_address(
    State(s): State<AppState>,
    UserId(user_id): UserId,
) -> Result<Json<AddressResponse>, AppError> {
    Ok(Json(services::get_or_create_address(&s, user_id).await?))
}

pub async fn list_deposits(
    State(s): State<AppState>,
    UserId(user_id): UserId,
    Query(q): Query<ListDepositsQuery>,
) -> Result<Json<Vec<CryptoDepositResponse>>, AppError> {
    let mut conn = s.postgres.acquire().await?;
    let limit = q.limit.unwrap_or(50).clamp(1, 100);
    let rows = repo::list_user_deposits(&mut conn, user_id, q.before, limit).await?;
    Ok(Json(rows.into_iter().map(|d| CryptoDepositResponse::new(d, s.confirmations)).collect()))
}