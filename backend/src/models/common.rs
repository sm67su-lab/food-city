use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ApiError>,
    pub timestamp: DateTime<Utc>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self { success: true, data: Some(data), error: None, timestamp: Utc::now() }
    }
    pub fn error(code: &str, message: &str) -> Self {
        Self { success: false, data: None, error: Some(ApiError { code: code.to_string(), message: message.to_string() }), timestamp: Utc::now() }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError { pub code: String, pub message: String }

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_page")] pub page: i64,
    #[serde(default = "default_per_page")] pub per_page: i64,
}

fn default_page() -> i64 { 1 }
fn default_per_page() -> i64 { 20 }

impl PaginationParams {
    pub fn offset(&self) -> i64 { (self.page - 1) * self.per_page }
    pub fn limit(&self) -> i64 { self.per_page }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationMeta {
    pub page: i64, pub per_page: i64, pub total: i64, pub total_pages: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdempotencyKey(pub String);

impl IdempotencyKey {
    pub fn new() -> Self { Self(Uuid::new_v4().to_string()) }
}

impl Default for IdempotencyKey { fn default() -> Self { Self::new() } }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub label: Option<String>, pub street: String, pub city: String,
    pub state: String, pub postal_code: String, pub country: String,
    pub latitude: Option<f64>, pub longitude: Option<f64>,
    pub delivery_instructions: Option<String>,
}
