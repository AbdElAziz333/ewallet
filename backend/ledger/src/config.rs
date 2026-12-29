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
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "ledger".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8084".into()),
            },
            postgres: PostgresConfig {
                host: std::env::var("POSTGRES_HOST").expect("POSTGRES_HOST must be set"),
                port: std::env::var("POSTGRES_PORT").expect("POSTGRES_PORT must be set").trim().parse::<u16>().expect("POSTGRES_PORT must be a valid u16"),
                user: std::env::var("POSTGRES_USER").expect("POSTGRES_USER must be set"),
                password: std::env::var("POSTGRES_PASSWORD").expect("POSTGRES_PASSWORD must be set"),
                db: String::from("ledger"),
                sslmode: std::env::var("POSTGRES_SSLMODE").expect("POSTGRES_SSLMODE must be set"),
            },
        }
    }
}