#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub postgres: PostgresConfig,
}

#[derive(Clone)]
pub struct ServerConfig {
    pub name: String,
    pub port: String
}

#[derive(Clone)]
pub struct PostgresConfig {
    pub url: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "auth".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8081".into()),
            },
            postgres: PostgresConfig { url: std::env::var("POSTGRES_URL").unwrap_or_else(|_| "postgres://aziz:aziz333@localhost:5432/auth?sslmode=disable".into())}
        }
    }
}