use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Restaurant {
    pub id: Uuid, pub owner_id: Uuid, pub name: String, pub description: Option<String>,
    pub cuisine_type: String, pub street: String, pub city: String, pub state: String,
    pub postal_code: String, pub latitude: f64, pub longitude: f64, pub phone: String,
    pub email: Option<String>, pub logo_url: Option<String>, pub banner_url: Option<String>,
    pub rating: f64, pub rating_count: i32, pub delivery_fee: f64, pub minimum_order: f64,
    pub estimated_delivery_time: i32, pub is_active: bool, pub is_verified: bool,
    pub commission_rate: f64, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateRestaurantRequest {
    #[validate(length(min = 1, max = 255))] pub name: String,
    pub description: Option<String>,
    #[validate(length(min = 1))] pub cuisine_type: String,
    #[validate(length(min = 1))] pub street: String,
    #[validate(length(min = 1))] pub city: String,
    #[validate(length(min = 1))] pub state: String,
    #[validate(length(min = 1))] pub postal_code: String,
    pub latitude: f64, pub longitude: f64,
    #[validate(length(min = 1))] pub phone: String,
    #[validate(email)] pub email: Option<String>,
    pub logo_url: Option<String>, pub banner_url: Option<String>,
    pub delivery_fee: Option<f64>, pub minimum_order: Option<f64>,
    pub estimated_delivery_time: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateRestaurantRequest {
    pub name: Option<String>, pub description: Option<String>, pub cuisine_type: Option<String>,
    pub phone: Option<String>, pub email: Option<String>, pub logo_url: Option<String>,
    pub banner_url: Option<String>, pub delivery_fee: Option<f64>,
    pub minimum_order: Option<f64>, pub estimated_delivery_time: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RestaurantFilters {
    pub cuisine_type: Option<String>, pub city: Option<String>, pub search: Option<String>,
    pub min_rating: Option<f64>, pub max_delivery_fee: Option<f64>,
    pub max_delivery_time: Option<i32>, pub lat: Option<f64>, pub lng: Option<f64>,
    pub radius_km: Option<f64>, pub sort_by: Option<String>, pub sort_order: Option<String>,
    #[serde(flatten)] pub pagination: super::common::PaginationParams,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestaurantSummary {
    pub id: Uuid, pub name: String, pub cuisine_type: String,
    pub rating: f64, pub rating_count: i32, pub delivery_fee: f64,
    pub estimated_delivery_time: i32, pub logo_url: Option<String>, pub is_active: bool,
}

impl From<Restaurant> for RestaurantSummary {
    fn from(r: Restaurant) -> Self {
        Self { id: r.id, name: r.name, cuisine_type: r.cuisine_type, rating: r.rating,
            rating_count: r.rating_count, delivery_fee: r.delivery_fee,
            estimated_delivery_time: r.estimated_delivery_time, logo_url: r.logo_url, is_active: r.is_active }
    }
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BusinessHours {
    pub id: Uuid, pub restaurant_id: Uuid, pub day_of_week: i16,
    pub open_time: String, pub close_time: String, pub is_closed: bool,
}
