use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use crate::{models::common::*, services::AppState};

pub async fn dashboard_stats(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"total_users": 0, "total_orders": 0, "total_restaurants": 0, "revenue_today": 0.00}))))
}

pub async fn list_users(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"users": []}))))
}

pub async fn list_restaurants_admin(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"restaurants": []}))))
}

pub async fn list_orders_admin(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"orders": []}))))
}

pub async fn update_order_status(_state: web::Data<AppState>, _path: web::Path<Uuid>, _body: web::Json<crate::models::order::UpdateOrderStatusRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Status updated"}))))
}
