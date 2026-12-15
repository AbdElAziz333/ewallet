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
    pub url: String,
}

impl Config {
    pub fn from_env() -> Self {
        let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into());
        let master_secret = std::env::var("MASTER_SECRET").expect("MASTER_SECRET must be set");
        assert!(master_secret.len() >= 32, "MASTER_SECRET must be at least 32 characters");

        Self {
            server: ServerConfig { name: env("APP_NAME", "indexer"), port: env("APP_PORT", "8083") },
            postgres: PostgresConfig { url: std::env::var("POSTGRES_URL").expect("POSTGRES_URL must be set") },
            ledger_url: env("LEDGER_URL", "http://localhost:8084"),
            internal_token: std::env::var("INTERNAL_TOKEN").expect("INTERNAL_TOKEN must be set"),
            eth_rpc_url: env("ETH_RPC_URL", "https://ethereum-sepolia-rpc.publicnode.com"),
            master_secret,
            confirmations: env("CONFIRMATIONS", "6").parse().expect("CONFIRMATIONS must be a number"),
            poll_interval_secs: env("POLL_INTERVAL_SECS", "12").parse().expect("POLL_INTERVAL_SECS must be a number"),
            start_block: std::env::var("START_BLOCK").ok().and_then(|v| v.parse().ok()),
        }
    }
}