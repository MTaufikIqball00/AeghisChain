use crate::middleware::RateLimiter;
use aegis_core::AppConfig;
use aegis_storage::Database;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Database,
    pub http_client: reqwest::Client,
    pub rate_limiter: RateLimiter,
}

impl AppState {
    pub fn new(config: AppConfig, db: Database) -> Self {
        let rate_limiter = RateLimiter::new(config.rate_limit_per_minute);
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .expect("failed to build reqwest client");
        Self {
            config: Arc::new(config),
            db,
            http_client,
            rate_limiter,
        }
    }
}
