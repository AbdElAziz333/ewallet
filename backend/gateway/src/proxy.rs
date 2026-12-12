use std::{sync::Arc, time::Instant};

use axum::{
    body::{to_bytes, Body},
    extract::State,
    http::{header, HeaderMap, HeaderName, HeaderValue, Request},
    response::Response,
};
use reqwest::Client;
use uuid::Uuid;

use crate::{
    auth::Jwt,
    config::{AuthMode, Route},
    error::GatewayError,
};

/// Request bodies are buffered. Money APIs only need tiny JSON bodies, so keep this small.
const MAX_BODY_BYTES: usize = 1024 * 1024;

const USER_ID_HEADER: HeaderName = HeaderName::from_static("x-user-id");
const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

/// Headers a client must never be able to set toward the downstream services.
const STRIPPED_FROM_CLIENT: [HeaderName; 4] = [
    USER_ID_HEADER, // identity is set by the gateway only
    HeaderName::from_static("x-internal-token"), // service-to-service secret
    REQUEST_ID_HEADER, // gateway generates its own
    header::AUTHORIZATION, // downstream services trust X-User-Id, not the JWT
];

/// Hop-by-hop headers must not be forwarded (RFC 9110 / 9112).
const HOP_BY_HOP: [HeaderName; 8] = [
    header::CONNECTION,
    HeaderName::from_static("keep-alive"),
    header::PROXY_AUTHENTICATE,
    header::PROXY_AUTHORIZATION,
    header::TE,
    header::TRAILER,
    header::TRANSFER_ENCODING,
    header::UPGRADE,
];

#[derive(Clone)]
pub struct ProxyState {
    pub client: Client,
    pub routes: Arc<Vec<Route>>,
    pub jwt: Jwt,
}

pub async fn proxy_handler(
    State(state): State<ProxyState>,
    req: Request<Body>,
) -> Result<Response, GatewayError> {
    let started = Instant::now();
    let (parts, body) = req.into_parts();
    let path = parts.uri.path();

    reject_suspicious_path(path)?;

    let route = state.routes.iter().find(|r| r.matches(path)).ok_or(GatewayError::NotFound)?;

    // authenticate BEFORE reading the body
    let user_id = match route.auth {
        AuthMode::Required => Some(state.jwt.authenticate(&parts.headers)?),
        AuthMode::Public => None,
    };

    let request_id = Uuid::new_v4().to_string();
    let target = route.target(&parts.uri);

    let mut headers = filter_headers(&parts.headers);
    headers.remove(header::HOST); // reqwest sets Host from the target URL
    headers.remove(header::CONTENT_LENGTH); // recomputed from the buffered body
    for name in &STRIPPED_FROM_CLIENT {
        headers.remove(name);
    }
    headers.insert(REQUEST_ID_HEADER, HeaderValue::from_str(&request_id).expect("uuid is a valid header"));
    if let Some(id) = user_id {
        headers.insert(USER_ID_HEADER, HeaderValue::from_str(&id.to_string()).expect("uuid is a valid header"));
    }

    let body = to_bytes(body, MAX_BODY_BYTES)
        .await
        .map_err(|_| GatewayError::PayloadTooLarge)?;

    let method = parts.method.clone();
    let upstream = state
        .client
        .request(parts.method, target)
        .headers(headers)
        .body(body)
        .send()
        .await
        .map_err(|e| {
            tracing::error!(%request_id, "upstream error: {e}");
            if e.is_timeout() {
                GatewayError::GatewayTimeout
            } else {
                GatewayError::BadGateway
            }
        })?;

    let status = upstream.status();
    let mut resp_headers = filter_headers(upstream.headers());
    resp_headers.insert(REQUEST_ID_HEADER, HeaderValue::from_str(&request_id).expect("uuid is a valid header"));

    tracing::info!(
        %request_id,
        %method,
        path = parts.uri.path(),
        status = status.as_u16(),
        user = user_id.map(|u| u.to_string()).unwrap_or_else(|| "-".into()),
        elapsed_ms = started.elapsed().as_millis() as u64,
        "proxied"
    );

    // Stream the upstream body straight through without buffering it.
    let mut response = Response::new(Body::from_stream(upstream.bytes_stream()));
    *response.status_mut() = status;
    *response.headers_mut() = resp_headers;
    Ok(response)
}

/// reqwest normalizes `..` segments, so `/api/v1/accounts/../../internal/x` could escape the
/// route prefix and reach paths that are not exposed. Refuse anything that looks like traversal.
fn reject_suspicious_path(path: &str) -> Result<(), GatewayError> {
    let lower = path.to_ascii_lowercase();
    let bad = path.split('/').any(|s| s == "." || s == "..")
        || lower.contains("%2e")
        || lower.contains("%2f")
        || lower.contains("%5c")
        || path.contains('\\')
        || path.contains("//");
    if bad {
        Err(GatewayError::BadRequest("invalid path"))
    } else {
        Ok(())
    }
}

/// Copies headers, dropping hop-by-hop ones and any named in `Connection`.
fn filter_headers(src: &HeaderMap) -> HeaderMap {
    let extra: Vec<String> = src
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .map(|s| s.trim().to_ascii_lowercase())
        .collect();

    let mut out = HeaderMap::with_capacity(src.len());
    for (name, value) in src {
        if HOP_BY_HOP.contains(name) || extra.iter().any(|e| e == name.as_str()) {
            continue;
        }
        out.append(name.clone(), value.clone());
    }
    out
}