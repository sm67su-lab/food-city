pub mod auth_service;
pub mod stripe_service;

use crate::db::Database;
use redis::aio::ConnectionManager;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: Database,
    pub redis: ConnectionManager,
    pub config: crate::config::AppConfig,
}

impl AppState {
    pub fn new(db: Database, redis: ConnectionManager, config: crate::config::AppConfig) -> Self {
        Self { db, redis, config }
    }
}
