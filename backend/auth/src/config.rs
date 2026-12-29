#[derive(Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub postgres: PostgresConfig,
    // pub redis: RedisConfig,
    pub jwt: JwtConfig,
}

#[derive(Clone)]
pub struct ServerConfig {
    pub name: String,
    pub port: String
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

// #[derive(Clone)]
// pub struct RedisConfig {
//     pub url: String,
// }

#[derive(Clone)]
pub struct JwtConfig {
    pub jwt_secret: String,
    pub access_token_ttl: i64,
    pub refresh_token_ttl: i64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                name: std::env::var("APP_NAME").unwrap_or_else(|_| "auth".into()),
                port: std::env::var("APP_PORT").unwrap_or_else(|_| "8081".into()),
            },
            postgres: PostgresConfig {
                host: std::env::var("POSTGRES_HOST").expect("POSTGRES_HOST must be set"),
                port: std::env::var("POSTGRES_PORT").expect("POSTGRES_PORT must be set").trim().parse::<u16>().expect("POSTGRES_PORT must be a valid u16"),
                user: std::env::var("POSTGRES_USER").expect("POSTGRES_USER must be set"),
                password: std::env::var("POSTGRES_PASSWORD").expect("POSTGRES_PASSWORD must be set"),
                db: String::from("auth"),
                sslmode: std::env::var("POSTGRES_SSLMODE").expect("POSTGRES_SSLMODE must be set"),
            },
            // redis: RedisConfig {
            //     url: std::env::var("REDIS_URL").expect("REDIS_URL must be set")
            // },
            jwt: JwtConfig { 
                jwt_secret: std::env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
                access_token_ttl: std::env::var("ACCESS_TOKEN_TTL")
                .expect("ACCESS_TOKEN_TTL must be set")
                .trim()
                .parse::<i64>()
                .expect("ACCESS_TOKEN_TTL must be a valid i64"),
                refresh_token_ttl: std::env::var("REFRESH_TOKEN_TTL")
                .expect("REFRESH_TOKEN_TTL must be set")
                .trim()
                .parse::<i64>()
                .expect("REFRESH_TOKEN_TTL must be a valid i64"),
            }
        }
    }
}