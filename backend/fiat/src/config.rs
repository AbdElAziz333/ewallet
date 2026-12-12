#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub postgres: PostgresConfig,
    pub ledger_url: String,
    pub internal_token: String,
    pub webhook_secret: String,
}

#[derive(Clone)]
pub struct ServerConfig {
    pub name: String,
    pub port: String,
}

#[derive(Clone)]
pub struct PostgresConfig {
    pub url: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "fiat".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8085".into()),
            },
            postgres: PostgresConfig {
                url: std::env::var("POSTGRES_URL").expect("POSTGRES_URL must be set"),
            },
            ledger_url: std::env::var("LEDGER_URL").unwrap_or_else(|_| "http://localhost:8084".into()),
            internal_token: std::env::var("INTERNAL_TOKEN").expect("INTERNAL_TOKEN must be set"),
            webhook_secret: std::env::var("WEBHOOK_SECRET").expect("WEBHOOK_SECRET must be set"),
        }
    }
}