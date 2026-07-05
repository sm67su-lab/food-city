use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use crate::{models::common::*, services::AppState};

pub async fn create_order(_state: web::Data<AppState>, _body: web::Json<crate::models::order::CreateOrderRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Created().json(ApiResponse::success(serde_json::json!({"order_id": Uuid::new_v4()}))))
}

pub async fn list_orders(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"orders": []}))))
}

pub async fn get_order(_state: web::Data<AppState>, path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"order_id": path.into_inner(), "status": "pending"}))))
}

pub async fn cancel_order(_state: web::Data<AppState>, _path: web::Path<Uuid>, _body: web::Json<crate::models::order::CancelOrderRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Cancelled"}))))
}

pub async fn track_order(_state: web::Data<AppState>, path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"order_id": path.into_inner(), "status": "preparing"}))))
}
