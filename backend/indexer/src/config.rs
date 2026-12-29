#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub postgres: PostgresConfig,
    pub ledger_url: String,
    pub internal_token: String,
    pub eth_rpc_url: String,
    pub master_secret: String,
    pub confirmations: i64,
    pub poll_interval_secs: u64,
    pub start_block: Option<i64>,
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
        // let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into());
        let master_secret = std::env::var("MASTER_SECRET").expect("MASTER_SECRET must be set");
        assert!(master_secret.len() >= 32, "MASTER_SECRET must be at least 32 characters");

        Self {
            server: ServerConfig { 
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "indexer".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8083".into())
            },
            postgres: PostgresConfig {
                host: std::env::var("POSTGRES_HOST").expect("POSTGRES_HOST must be set"),
                port: std::env::var("POSTGRES_PORT").expect("POSTGRES_PORT must be set").trim().parse::<u16>().expect("POSTGRES_PORT must be a valid u16"),
                user: std::env::var("POSTGRES_USER").expect("POSTGRES_USER must be set"),
                password: std::env::var("POSTGRES_PASSWORD").expect("POSTGRES_PASSWORD must be set"),
                db: String::from("indexer"),
                sslmode: std::env::var("POSTGRES_SSLMODE").expect("POSTGRES_SSLMODE must be set"),
            },
            ledger_url: std::env::var("LEDGER_URL").unwrap_or_else(|_| "http://localhost:8084".into()),
            internal_token: std::env::var("INTERNAL_TOKEN").expect("INTERNAL_TOKEN must be set"),
            eth_rpc_url: std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "https://ethereum-sepolia-rpc.publicnode.com".into()),
            master_secret,
            confirmations: std::env::var("CONFIRMATIONS").unwrap_or_else(|_| "6".into()).parse().expect("CONFIRMATIONS must be a number"),
            poll_interval_secs: std::env::var("POLL_INTERVAL_SECS").unwrap_or_else(|_| "12".into()).parse().expect("POLL_INTERVAL_SECS must be a number"),
            start_block: std::env::var("START_BLOCK").ok().and_then(|v| v.parse().ok()),
        }
    }
}