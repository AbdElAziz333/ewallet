use axum::{
    Json, Router, body::Bytes, extract::{Query, State}, http::{HeaderMap, StatusCode}, routing::{get, post},
};

use crate::{
    models::*, error::AppError, extractors::UserId, repositories as repo, services, signature,
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        // public: gateway verifies the JWT and sets X-User-Id
        .route("/fiat/deposits", post(create_deposit).get(list_deposits))
        
        // webhook: no JWT, verified by HMAC signature instead
        .route("/webhooks/mock", post(mock_webhook))
}

pub async fn health() -> &'static str {
    "service up"
}

pub async fn create_deposit(
    State(s): State<AppState>,
    UserId(user_id): UserId,
    headers: HeaderMap,
    Json(req): Json<CreateDepositRequest>,
) -> Result<(StatusCode, Json<DepositResponse>), AppError> {
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Validation("Idempotency-Key header is required".into()))?;
    let res = services::create_deposit(&s.postgres, user_id, key, req).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn list_deposits(
    State(s): State<AppState>,
    UserId(user_id): UserId,
    Query(q): Query<ListDepositsQuery>,
) -> Result<Json<Vec<DepositResponse>>, AppError> {
    let mut conn = s.postgres.acquire().await?;
    let limit = q.limit.unwrap_or(50).clamp(1, 100);
    let rows = repo::list_deposits(&mut conn, user_id, q.before, limit).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

/// No JWT here (the provider calls it). Authenticity comes from the HMAC signature
/// over the RAW body, so we take `Bytes` and parse the JSON ourselves afterwards.
pub async fn mock_webhook(
    State(s): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, AppError> {
    let sig = headers
        .get("x-mock-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("missing signature".into()))?;

    if !signature::verify(&s.webhook_secret, &body, sig) {
        return Err(AppError::Unauthorized("invalid signature".into()));
    }

    let event: MockWebhookEvent = serde_json::from_slice(&body)
        .map_err(|e| AppError::Validation(format!("invalid payload: {e}")))?;

    services::handle_webhook(&s, event).await?;
    Ok(StatusCode::OK)
}