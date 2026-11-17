
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, patch},
    Json, Router,
};
use uuid::Uuid;
 
use super::{
    dto::{
        CreateUserRequest, ListUsersQuery, UpdateUserRequest, UpdateUserStatusRequest,
        UserResponse,
    },
    service::UserService,
};
use crate::error::AppError;

pub fn routes() -> Router<UserService> {
    Router::new()
        .route("/users", get(list_users).post(create_user))
        .route(
            "/users/{id}",
            get(get_user).patch(update_user).delete(delete_user),
        )
        .route("/users/{id}/status", patch(update_user_status))
}

async fn list_users(
    State(svc): State<UserService>,
    Query(q): Query<ListUsersQuery>,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    let users = svc.list(q).await?;
    Ok(Json(users.into_iter().map(UserResponse::from).collect()))
}

async fn get_user(
    State(svc): State<UserService>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>, AppError> {
    Ok(Json(svc.get(id).await?.into()))
}

async fn create_user(
    State(svc): State<UserService>,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let user = svc.create(req).await?;
    Ok((StatusCode::CREATED, Json(user.into())))
}

async fn update_user(
    State(svc): State<UserService>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, AppError> {
    Ok(Json(svc.update(id, req).await?.into()))
}

async fn update_user_status(
    State(svc): State<UserService>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserStatusRequest>,
) -> Result<Json<UserResponse>, AppError> {
    Ok(Json(svc.update_status(id, req).await?.into()))
}

async fn delete_user(
    State(svc): State<UserService>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    svc.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}