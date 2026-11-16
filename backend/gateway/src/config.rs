#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
}

#[derive(Clone)]
pub struct ServerConfig {
    pub name: String,
    pub port: String
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "gateway".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8080".into()),
            }
        }
    }
}