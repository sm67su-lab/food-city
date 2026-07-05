use actix_web::{web, HttpRequest, HttpResponse, Result};
use uuid::Uuid;
use crate::{models::common::*, services::AppState};

pub async fn create_payment_intent(_state: web::Data<AppState>, _body: web::Json<crate::models::payment::CreatePaymentIntentRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"client_secret": "pi_test_secret", "payment_intent_id": "pi_test"}))))
}

pub async fn confirm_payment(_state: web::Data<AppState>, _path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"status": "succeeded"}))))
}

pub async fn get_payment_status(_state: web::Data<AppState>, _path: web::Path<Uuid>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"status": "succeeded"}))))
}

pub async fn process_refund(_state: web::Data<AppState>, _body: web::Json<crate::models::payment::RefundRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({"refund_id": Uuid::new_v4()}))))
}

pub async fn stripe_webhook(_state: web::Data<AppState>, _req: HttpRequest, _body: web::Bytes) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({"received": true})))
}
