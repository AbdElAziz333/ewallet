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
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub db: String,
    pub sslmode: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "fiat".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8082".into()),
            },
            postgres: PostgresConfig {
                host: std::env::var("POSTGRES_HOST").expect("POSTGRES_HOST must be set"),
                port: std::env::var("POSTGRES_PORT").expect("POSTGRES_PORT must be set").trim().parse::<u16>().expect("POSTGRES_PORT must be a valid u16"),
                user: std::env::var("POSTGRES_USER").expect("POSTGRES_USER must be set"),
                password: std::env::var("POSTGRES_PASSWORD").expect("POSTGRES_PASSWORD must be set"),
                db: String::from("fiat"),
                sslmode: std::env::var("POSTGRES_SSLMODE").expect("POSTGRES_SSLMODE must be set"),
            },
            ledger_url: std::env::var("LEDGER_URL").unwrap_or_else(|_| "http://localhost:8084".into()),
            internal_token: std::env::var("INTERNAL_TOKEN").expect("INTERNAL_TOKEN must be set"),
            webhook_secret: std::env::var("WEBHOOK_SECRET").expect("WEBHOOK_SECRET must be set"),
        }
    }
}