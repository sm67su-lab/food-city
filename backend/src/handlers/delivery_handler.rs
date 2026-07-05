use actix_web::{web, HttpResponse, Result};
use crate::{models::common::*, services::AppState};

pub async fn update_location(_state: web::Data<AppState>, _body: web::Json<crate::models::delivery::DriverLocationUpdate>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Location updated"}))))
}

pub async fn get_nearby_drivers(_state: web::Data<AppState>, _query: web::Query<crate::models::delivery::NearbyDriversQuery>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"drivers": []}))))
}
