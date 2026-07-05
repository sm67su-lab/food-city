use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app_env: String,
    pub host: String,
    pub port: u16,
    pub frontend_url: String,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_refresh_secret: String,
    pub jwt_access_expiry: i64,
    pub jwt_refresh_expiry: i64,
    pub stripe_secret_key: String,
    pub stripe_webhook_secret: String,
    pub stripe_publishable_key: String,
    pub rate_limit_requests_per_minute: u32,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        dotenvy::dotenv().ok();
        let config = config::Config::builder()
            .add_source(config::Environment::default())
            .build()?;
        config.try_deserialize()
    }

    pub fn is_dev(&self) -> bool { self.app_env == "development" }
    pub fn is_production(&self) -> bool { self.app_env == "production" }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app_env: "development".to_string(),
            host: "0.0.0.0".to_string(),
            port: 8080,
            frontend_url: "http://localhost:5173".to_string(),
            database_url: "postgres://foodcity:foodcity@localhost:5432/foodcity".to_string(),
            redis_url: "redis://localhost:6379".to_string(),
            jwt_secret: "change_this_secret".to_string(),
            jwt_refresh_secret: "change_this_refresh_secret".to_string(),
            jwt_access_expiry: 900,
            jwt_refresh_expiry: 604800,
            stripe_secret_key: String::new(),
            stripe_webhook_secret: String::new(),
            stripe_publishable_key: String::new(),
            rate_limit_requests_per_minute: 60,
        }
    }
}
