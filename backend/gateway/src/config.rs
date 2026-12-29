use std::{sync::Arc, time::Duration};

use axum::http::Uri;
use reqwest::{redirect::Policy, Client};

use crate::config::AuthMode::{Public, Required};

#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub jwt_secret: String,
    pub routes: Arc<Vec<Route>>,
    pub client: Client,
}

#[derive(Clone)]
pub struct ServerConfig {
    pub name: String,
    pub port: String,
}

impl Config {
    pub fn from_env() -> Self {
        let env = |k: &str, default: &str| std::env::var(k).unwrap_or_else(|_| default.into());

        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
        assert!(jwt_secret.len() >= 32, "JWT_SECRET must be at least 32 characters");

        let auth = env("AUTH_SERVICE_URL", "http://localhost:8081");
        let indexer = env("INDEXER_SERVICE_URL", "http://localhost:8083");
        let ledger = env("LEDGER_SERVICE_URL", "http://localhost:8084");
        let fiat = env("FIAT_SERVICE_URL", "http://localhost:8082");

        let route = |from: &str, to: &str, target: &str, auth: AuthMode| Route {
            from_prefix: from.into(),
            to_prefix: to.into(),
            target_url: target.into(),
            auth,
        };

        // Order matters: first match wins, so specific public routes go before the
        // protected prefix that contains them. Anything NOT listed here (including every
        // /internal/* path of the ledger) is unreachable through the gateway.
        let routes = vec![
            // --- public ---
            route("/api/v1/auth/register", "/auth/register", &auth, Public),
            route("/api/v1/auth/login", "/auth/login", &auth, Public),
            route("/api/v1/auth/refresh", "/auth/refresh", &auth, Public),
            route("/webhooks/mock", "/webhooks/mock", &fiat, Public), // verified by HMAC in fiat
            // --- JWT required ---
            route("/api/v1/auth", "/auth", &auth, Required),
            route("/api/v1/users", "/users", &auth, Required),
            route("/api/v1/currencies", "/currencies", &ledger, Required),
            route("/api/v1/accounts", "/accounts", &ledger, Required),
            route("/api/v1/transfers", "/transfers", &ledger, Required),
            route("/api/v1/fiat", "/fiat", &fiat, Required),
            route("/api/v1/crypto", "/crypto", &indexer, Required),
        ];

        // One shared client = one connection pool to all upstreams.
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(5))
            .redirect(Policy::none()) // a gateway passes redirects through, it doesn't follow them
            .build()
            .expect("failed to build reqwest client");

        Self {
            server: ServerConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "gateway".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8080".into()),
            },            jwt_secret,
            routes: Arc::new(routes),
            client,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    /// A valid JWT is required; the gateway sets X-User-Id.
    Required,
    /// No JWT (login, register, signed webhooks).
    Public,
}

/// One row of the routing table: `from_prefix` on the gateway -> `to_prefix` on the upstream.
#[derive(Clone)]
pub struct Route {
    pub from_prefix: String,
    pub to_prefix: String,
    pub target_url: String,
    pub auth: AuthMode,
}

impl Route {
    /// Matches on whole path segments: "/api/v1/auth" matches "/api/v1/auth/login" but not "/api/v1/authx".
    pub fn matches(&self, path: &str) -> bool {
        path.strip_prefix(self.from_prefix.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    /// Rewrites `/api/v1/accounts/x?y=1` -> `{target_url}/accounts/x?y=1`.
    pub fn target(&self, uri: &Uri) -> String {
        let rest = uri.path().strip_prefix(self.from_prefix.as_str()).unwrap_or("");
        let mut url = format!("{}{}{}", self.target_url.trim_end_matches('/'), self.to_prefix, rest);
        if let Some(q) = uri.query() {
            url.push('?');
            url.push_str(q);
        }
        url
    }
}