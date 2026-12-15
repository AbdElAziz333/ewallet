use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,

    #[error("{0}")]
    Unauthorized(String),

    /// The ledger failed.
    #[error("upstream service error")]
    Upstream(String),

    /// The blockchain node failed.
    #[error("blockchain node error")]
    Rpc(String),

    #[error("internal error")]
    Internal(String),

    #[error("internal error")]
    Db(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Db(e)
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::Upstream(e.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Upstream(_) | AppError::Rpc(_) => StatusCode::BAD_GATEWAY,
            AppError::Internal(_) | AppError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        
        tracing::error!("{self:?}");
        (status, Json(json!({ "error": self.to_string() }))).into_response()
    }
}