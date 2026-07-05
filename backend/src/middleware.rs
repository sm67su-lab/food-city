use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    http::header::AUTHORIZATION, web, Error, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use std::{future::{ready, Ready}, rc::Rc};
use tracing::warn;
use crate::{config::AppConfig, services::auth_service};

pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static, S::Future: 'static, B: 'static
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService { service: Rc::new(service) }))
    }
}

pub struct AuthMiddlewareService<S> { service: Rc<S> }

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static, S::Future: 'static, B: 'static
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        Box::pin(async move {
            let config = req.app_data::<web::Data<AppConfig>>().expect("AppConfig not found");
            let token = req.headers().get(AUTHORIZATION).and_then(|h| h.to_str().ok()).and_then(|h| h.strip_prefix("Bearer "));
            match token {
                Some(token) => {
                    match auth_service::validate_access_token(token, &config.jwt_secret) {
                        Ok(user_info) => { req.extensions_mut().insert(user_info); service.call(req).await }
                        Err(_) => {
                            let response = HttpResponse::Unauthorized().json(serde_json::json!({"success": false, "error": {"code": "UNAUTHORIZED", "message": "Invalid or expired access token"}}));
                            let (http_req, _) = req.into_parts();
                            Ok(ServiceResponse::new(http_req, response.map_into_right_body()).map_into_left_body())
                        }
                    }
                }
                None => {
                    let response = HttpResponse::Unauthorized().json(serde_json::json!({"success": false, "error": {"code": "NO_TOKEN", "message": "Access token is required"}}));
                    let (http_req, _) = req.into_parts();
                    Ok(ServiceResponse::new(http_req, response.map_into_right_body()).map_into_left_body())
                }
            }
        })
    }
}

pub struct AdminMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AdminMiddleware
where S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static, S::Future: 'static, B: 'static
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AdminMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AdminMiddlewareService { service: Rc::new(service) }))
    }
}

pub struct AdminMiddlewareService<S> { service: Rc<S> }

impl<S, B> Service<ServiceRequest> for AdminMiddlewareService<S>
where S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static, S::Future: 'static, B: 'static
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;
    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        Box::pin(async move {
            let is_admin = req.extensions().get::<auth_service::TokenUserInfo>()
                .map(|info| info.role == "admin").unwrap_or(false);
            if !is_admin {
                let response = HttpResponse::Forbidden().json(serde_json::json!({"success": false, "error": {"code": "FORBIDDEN", "message": "Admin access required"}}));
                let (http_req, _) = req.into_parts();
                return Ok(ServiceResponse::new(http_req, response.map_into_right_body()).map_into_left_body());
            }
            service.call(req).await
        })
    }
}
