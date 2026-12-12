#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub postgres: PostgresConfig,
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
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "ledger".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8084".into()),
            },
            postgres: PostgresConfig {
                url: std::env::var("POSTGRES_URL").expect("POSTGRES_URL must be set"),
            },
        }
    }
}