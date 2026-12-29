use axum::{Json, Router, extract::{Path, State}, response::IntoResponse, routing::{get, post}};
use uuid::Uuid;
use validator::Validate;

use crate::model::{AuthResponse, LoginRequest, RefreshRequest, SignupRequest, TokenPair, UserDto};
use crate::error::AppError;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
    .route("/health", get(health_handler))
    .route("/auth/current", get(get_current))
    .route("/auth/signup", post(signup))
    .route("/auth/login", post(login))
    .route("/auth/refresh", post(refresh))
    .route("/auth/logout", post(logout))
}

async fn health_handler() -> impl IntoResponse {
    "service up"
}

async fn get_current(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserDto>, AppError> {
    let user = state.auth_service.get_current(id).await?;
    Ok(Json(user))
}

async fn signup(
    State(state): State<AppState>,
    Json(mut req): Json<SignupRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    req.email = req.email.trim().to_lowercase();
    req.validate()?;

    let res = state.auth_service.signup(req).await?;
    Ok(Json(res))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    req.validate()?;

    let res = state.auth_service.login(req).await?;
    Ok(Json(res))
}

async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<TokenPair>, AppError> {
    let tokens = state.auth_service.refresh(&req.refresh_token).await?;
    Ok(Json(tokens))
}

async fn logout(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<(), AppError> {
    state.auth_service.logout(&req.refresh_token).await
}