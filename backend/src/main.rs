//! Food City Backend
//! 
//! A production-grade food ordering and delivery API built with Actix-web.

use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpServer};
use tracing::info;
use tracing_actix_web::TracingLogger;

mod config;
mod db;
mod handlers;
mod middleware as app_middleware;
mod models;
mod routes;
mod services;
mod utils;
mod websocket;

use config::AppConfig;
use db::Database;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,actix_web=debug,sqlx=warn".into()),
        )
        .init();

    info!("Starting Food City Backend...");

    let config = AppConfig::from_env().expect("Failed to load configuration");
    info!("Configuration loaded successfully");

    let db = Database::new(&config.database_url)
        .await
        .expect("Failed to connect to database");
    info!("Database connection pool established");

    let redis = redis::Client::open(config.redis_url.as_str())
        .expect("Failed to connect to Redis");
    info!("Redis connection established");

    let server_config = config.clone();

    let server = HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(&server_config.frontend_url)
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::CONTENT_TYPE,
            ])
            .supports_credentials()
            .max_age(3600);

        App::new()
            .app_data(web::Data::new(db.clone()))
            .app_data(web::Data::new(redis.clone()))
            .app_data(web::Data::new(server_config.clone()))
            .wrap(TracingLogger::default())
            .wrap(middleware::Compress::default())
            .wrap(middleware::NormalizePath::trim())
            .wrap(cors)
            .service(routes::swagger_routes())
            .configure(routes::configure_routes)
            .service(routes::websocket_routes())
    })
    .bind((config.host.as_str(), config.port))?;

    info!("Server running on http://{}:{}", config.host, config.port);
    info!("API Docs: http://{}:{}/api/docs", config.host, config.port);

    server.run().await
}
