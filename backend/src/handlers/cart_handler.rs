use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use crate::{models::common::*, services::AppState};

pub async fn get_cart(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"items": [], "total": 0}))))
}

pub async fn add_item(_state: web::Data<AppState>, _body: web::Json<crate::models::cart::AddCartItemRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Item added"}))))
}

pub async fn update_item(_state: web::Data<AppState>, _path: web::Path<Uuid>, _body: web::Json<crate::models::cart::UpdateCartItemRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Updated"}))))
}

pub async fn remove_item(_state: web::Data<AppState>, _path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Removed"}))))
}

pub async fn clear_cart(_state: web::Data<AppState>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"message": "Cleared"}))))
}
