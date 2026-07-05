use actix_web::{web, HttpResponse};
use utoipa::OpenApi;
use utoipa_swagger_ui::{SwaggerUi, Url};
use crate::handlers::*;

#[derive(OpenApi)]
#[openapi(
    info(title = "Food City API", version = "0.1.0", description = "Food ordering and delivery platform API"),
    paths(
        auth_handler::register, auth_handler::login,
        health_handler::health, health_handler::ready,
        restaurant_handler::list_restaurants, restaurant_handler::get_restaurant
    ),
    components(schemas()),
    tags(
        (name = "Authentication", description = "User registration and login"),
        (name = "Health", description = "Health check endpoints"),
        (name = "Restaurants", description = "Restaurant browsing and search")
    )
)]
pub struct ApiDoc;

pub fn swagger_routes() -> SwaggerUi {
    SwaggerUi::new("/api/docs/{_:.*}").url("/api/openapi.json", ApiDoc::openapi())
}

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg
        .route("/api/v1/health", web::get().to(health_handler::health))
        .route("/api/v1/health/ready", web::get().to(health_handler::ready))
        .route("/api/v1/health/live", web::get().to(health_handler::live))
        .service(web::scope("/api/v1/auth")
            .route("/register", web::post().to(auth_handler::register))
            .route("/login", web::post().to(auth_handler::login))
            .route("/refresh", web::post().to(auth_handler::refresh_token))
            .route("/logout", web::post().to(auth_handler::logout))
            .route("/forgot-password", web::post().to(auth_handler::forgot_password)))
        .service(web::scope("/api/v1/restaurants")
            .route("", web::get().to(restaurant_handler::list_restaurants))
            .route("/{id}", web::get().to(restaurant_handler::get_restaurant))
            .route("/{id}/menu", web::get().to(restaurant_handler::get_restaurant_menu)))
        .service(web::scope("/api/v1/cart")
            .route("", web::get().to(cart_handler::get_cart))
            .route("/items", web::post().to(cart_handler::add_item))
            .route("/items/{id}", web::put().to(cart_handler::update_item))
            .route("/items/{id}", web::delete().to(cart_handler::remove_item))
            .route("", web::delete().to(cart_handler::clear_cart)))
        .service(web::scope("/api/v1/orders")
            .route("", web::post().to(order_handler::create_order))
            .route("", web::get().to(order_handler::list_orders))
            .route("/{id}", web::get().to(order_handler::get_order))
            .route("/{id}/cancel", web::post().to(order_handler::cancel_order))
            .route("/{id}/track", web::get().to(order_handler::track_order)))
        .service(web::scope("/api/v1/payments")
            .route("/intent", web::post().to(payment_handler::create_payment_intent))
            .route("/{id}/confirm", web::post().to(payment_handler::confirm_payment))
            .route("/{id}/status", web::get().to(payment_handler::get_payment_status))
            .route("/refund", web::post().to(payment_handler::process_refund)))
        .service(web::scope("/api/v1/reviews")
            .route("", web::post().to(review_handler::create_review))
            .route("/{id}", web::get().to(review_handler::get_review)))
        .service(web::scope("/api/v1/users")
            .route("/me", web::get().to(user_handler::get_profile))
            .route("/me", web::put().to(user_handler::update_profile))
            .route("/me/addresses", web::get().to(user_handler::list_addresses))
            .route("/me/addresses", web::post().to(user_handler::add_address))
            .route("/me/orders", web::get().to(user_handler::list_my_orders)))
        .route("/api/v1/webhooks/stripe", web::post().to(payment_handler::stripe_webhook))
        .service(web::scope("/api/v1/admin")
            .route("/dashboard", web::get().to(admin_handler::dashboard_stats))
            .route("/users", web::get().to(admin_handler::list_users))
            .route("/restaurants", web::get().to(admin_handler::list_restaurants_admin))
            .route("/orders", web::get().to(admin_handler::list_orders_admin)))
        .default_service(web::route().to(|| async {
            HttpResponse::NotFound().json(serde_json::json!({"success": false, "error": {"code": "NOT_FOUND", "message": "Resource not found"}}))
        }));
}

pub fn websocket_routes() -> actix_web::Scope {
    web::scope("/ws").route("/orders/{order_id}", web::get().to(crate::websocket::order_websocket))
}
