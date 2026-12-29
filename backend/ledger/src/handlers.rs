use axum::{
    Json, Router, extract::{Path, Query, State}, http::{HeaderMap, StatusCode}, middleware, routing::{get, post},
};
use uuid::Uuid;

use crate::{
    error::AppError, extractors::{UserId, require_internal_token}, models::{Currency, *}, repositories as repo, services, state::AppState,
};

pub fn routes(state: AppState) -> Router {
    let public = Router::new()
        .route("/health", get(health))
        .route("/currencies", get(list_currencies))
        .route("/accounts", get(list_accounts))
        .route("/accounts/{id}/entries", get(list_entries))
        .route("/transfers", post(create_transfer));

    let internal = Router::new()
        .route("/internal/transactions", post(post_transaction))
        .route("/internal/accounts", post(get_or_create_account))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_internal_token));

    Router::new().merge(public).merge(internal).with_state(state)
}

pub async fn health() -> &'static str {
    "service up"
}

pub async fn list_currencies(State(s): State<AppState>) -> Result<Json<Vec<Currency>>, AppError> {
    let mut conn = s.postgres.acquire().await?;
    Ok(Json(repo::list_currencies(&mut conn).await?))
}

pub async fn list_accounts(
    State(s): State<AppState>,
    UserId(user_id): UserId,
) -> Result<Json<Vec<AccountResponse>>, AppError> {
    let mut conn = s.postgres.acquire().await?;
    Ok(Json(repo::list_accounts(&mut conn, user_id).await?))
}

pub async fn list_entries(
    State(s): State<AppState>,
    UserId(user_id): UserId,
    Path(account_id): Path<Uuid>,
    Query(q): Query<ListEntriesQuery>,
) -> Result<Json<Vec<EntryResponse>>, AppError> {
    let mut conn = s.postgres.acquire().await?;

    // users may only read their own accounts (404 rather than 403, don't leak existence)
    if !repo::account_belongs_to(&mut conn, account_id, user_id).await? {
        return Err(AppError::NotFound);
    }

    let limit = q.limit.unwrap_or(50).clamp(1, 100);
    Ok(Json(repo::list_entries(&mut conn, account_id, q.before, limit).await?))
}

pub async fn create_transfer(
    State(s): State<AppState>,
    UserId(user_id): UserId,
    headers: HeaderMap,
    Json(req): Json<TransferRequest>,
) -> Result<(StatusCode, Json<TransactionResponse>), AppError> {
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Validation("Idempotency-Key header is required".into()))?;

    let res = services::transfer(&s.postgres, user_id, key, req).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn post_transaction(
    State(s): State<AppState>,
    Json(req): Json<PostTransactionRequest>,
) -> Result<(StatusCode, Json<TransactionResponse>), AppError> {
    let res = services::post_transaction(&s.postgres, req).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn get_or_create_account(
    State(s): State<AppState>,
    Json(req): Json<CreateAccountRequest>,
) -> Result<Json<AccountResponse>, AppError> {
    Ok(Json(services::get_or_create_account(&s.postgres, req.user_id, &req.currency_code).await?))
}