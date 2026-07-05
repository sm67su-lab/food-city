use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use crate::{models::common::*, services::AppState};

pub async fn create_review(_state: web::Data<AppState>, _body: web::Json<crate::models::review::CreateReviewRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Created().json(ApiResponse::success(serde_json::json!({"review_id": Uuid::new_v4()}))))
}

pub async fn get_review(_state: web::Data<AppState>, path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"review_id": path.into_inner()}))))
}

pub async fn list_reviews(_state: web::Data<AppState>, _path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"reviews": []}))))
}
