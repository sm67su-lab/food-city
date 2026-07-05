use actix_web::{HttpResponse, Result};
use serde_json::json;

pub async fn health() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({"status": "healthy", "service": "food-city-backend", "version": env!("CARGO_PKG_VERSION"), "timestamp": chrono::Utc::now().to_rfc3339()})))
}

pub async fn ready() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({"status": "ready", "timestamp": chrono::Utc::now().to_rfc3339()})))
}

pub async fn live() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({"status": "alive"})))
}
