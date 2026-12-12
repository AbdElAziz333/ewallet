use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum GatewayError {
    BadRequest(&'static str),
    Unauthorized(&'static str),
    NotFound,
    PayloadTooLarge,
    BadGateway,
    GatewayTimeout,
}

impl IntoResponse for GatewayError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            GatewayError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            GatewayError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m),
            GatewayError::NotFound => (StatusCode::NOT_FOUND, "not found"),
            GatewayError::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "request body too large"),
            GatewayError::BadGateway => (StatusCode::BAD_GATEWAY, "upstream unavailable"),
            GatewayError::GatewayTimeout => (StatusCode::GATEWAY_TIMEOUT, "upstream timed out"),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}