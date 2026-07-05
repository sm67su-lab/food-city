use actix_web::{web, HttpRequest, HttpResponse, Result};
use serde_json::json;
use tracing::error;
use validator::Validate;
use crate::{models::{common::ApiResponse, user::*}, services::{auth_service, AppState}};

pub async fn register(state: web::Data<AppState>, body: web::Json<CreateUserRequest>) -> Result<HttpResponse> {
    if let Err(errors) = body.validate() {
        return Ok(HttpResponse::BadRequest().json(ApiResponse::<()>::error("VALIDATION_ERROR", &format!("Validation failed: {}", errors))));
    }
    match auth_service::register(&state.db, &body).await {
        Ok(auth_response) => Ok(HttpResponse::Created().json(ApiResponse::success(auth_response))),
        Err(auth_service::AuthError::EmailExists) => Ok(HttpResponse::Conflict().json(ApiResponse::<()>::error("EMAIL_EXISTS", "An account with this email already exists"))),
        Err(auth_service::AuthError::PhoneExists) => Ok(HttpResponse::Conflict().json(ApiResponse::<()>::error("PHONE_EXISTS", "An account with this phone number already exists"))),
        Err(e) => { error!("Registration error: {}", e); Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error("INTERNAL_ERROR", "An unexpected error occurred"))) }
    }
}

pub async fn login(state: web::Data<AppState>, body: web::Json<LoginRequest>) -> Result<HttpResponse> {
    if let Err(errors) = body.validate() {
        return Ok(HttpResponse::BadRequest().json(ApiResponse::<()>::error("VALIDATION_ERROR", &format!("Validation failed: {}", errors))));
    }
    match auth_service::login(&state.db, &body).await {
        Ok(auth_response) => Ok(HttpResponse::Ok().json(ApiResponse::success(auth_response))),
        Err(auth_service::AuthError::InvalidCredentials) => Ok(HttpResponse::Unauthorized().json(ApiResponse::<()>::error("INVALID_CREDENTIALS", "Invalid email or password"))),
        Err(e) => { error!("Login error: {}", e); Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error("INTERNAL_ERROR", "An unexpected error occurred"))) }
    }
}

pub async fn refresh_token(state: web::Data<AppState>, req: HttpRequest) -> Result<HttpResponse> {
    let refresh_token = match req.cookie("refresh_token") {
        Some(cookie) => cookie.value().to_string(),
        None => return Ok(HttpResponse::Unauthorized().json(ApiResponse::<()>::error("NO_REFRESH_TOKEN", "Refresh token not found"))),
    };
    match auth_service::refresh_token(&state.db, &refresh_token, &state.config.jwt_refresh_secret).await {
        Ok((access_token, new_refresh_token)) => {
            let cookie = actix_web::cookie::Cookie::build("refresh_token", new_refresh_token)
                .http_only(true).secure(state.config.is_production()).same_site(actix_web::cookie::SameSite::Strict)
                .path("/").max_age(actix_web::cookie::time::Duration::days(7)).finish();
            Ok(HttpResponse::Ok().cookie(cookie).json(ApiResponse::success(json!({"access_token": access_token, "expires_in": 900}))))
        }
        Err(_) => Ok(HttpResponse::Unauthorized().json(ApiResponse::<()>::error("INVALID_REFRESH_TOKEN", "Refresh token is invalid or expired"))),
    }
}

pub async fn logout(state: web::Data<AppState>, req: HttpRequest) -> Result<HttpResponse> {
    if let Some(user_id_str) = req.headers().get("x-user-id") {
        if let Ok(user_id_str) = user_id_str.to_str() {
            if let Ok(user_id) = uuid::Uuid::parse_str(user_id_str) {
                let _ = auth_service::logout(&state.db, user_id).await;
            }
        }
    }
    let clear_cookie = actix_web::cookie::Cookie::build("refresh_token", "").http_only(true).path("/")
        .max_age(actix_web::cookie::time::Duration::seconds(0)).finish();
    Ok(HttpResponse::Ok().cookie(clear_cookie).json(ApiResponse::success(json!({"message": "Logged out successfully"}))))
}

pub async fn forgot_password(_state: web::Data<AppState>, body: web::Json<ForgotPasswordRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(json!({"message": "If an account exists with this email, a password reset link has been sent"}))))
}
