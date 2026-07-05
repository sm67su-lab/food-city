use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;
use crate::{models::{common::*, restaurant::*, menu::*}, services::AppState};

pub async fn list_restaurants(state: web::Data<AppState>, query: web::Query<RestaurantFilters>) -> Result<HttpResponse> {
    let restaurants: Vec<Restaurant> = sqlx::query_as::<_, Restaurant>("SELECT * FROM restaurants WHERE is_active = true AND is_verified = true LIMIT 20")
        .fetch_all(&*state.db).await.map_err(|_| actix_web::error::ErrorInternalServerError("DB error"))?;
    let summaries: Vec<RestaurantSummary> = restaurants.into_iter().map(Into::into).collect();
    Ok(HttpResponse::Ok().json(ApiResponse::success(PaginatedResponse { data: summaries, pagination: PaginationMeta { page: 1, per_page: 20, total: 0, total_pages: 0 } })))
}

pub async fn get_restaurant(state: web::Data<AppState>, path: web::Path<Uuid>) -> Result<HttpResponse> {
    let restaurant: Option<Restaurant> = sqlx::query_as::<_, Restaurant>("SELECT * FROM restaurants WHERE id = $1")
        .bind(path.into_inner()).fetch_optional(&*state.db).await.map_err(|_| actix_web::error::ErrorInternalServerError("DB error"))?;
    match restaurant {
        Some(r) => Ok(HttpResponse::Ok().json(ApiResponse::success(r))),
        None => Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error("NOT_FOUND", "Restaurant not found"))),
    }
}

pub async fn get_restaurant_menu(state: web::Data<AppState>, path: web::Path<Uuid>) -> Result<HttpResponse> {
    let restaurant_id = path.into_inner();
    let categories: Vec<MenuCategory> = sqlx::query_as::<_, MenuCategory>("SELECT * FROM menu_categories WHERE restaurant_id = $1 ORDER BY sort_order")
        .bind(restaurant_id).fetch_all(&*state.db).await.map_err(|_| actix_web::error::ErrorInternalServerError("DB error"))?;
    let items: Vec<MenuItem> = sqlx::query_as::<_, MenuItem>("SELECT * FROM menu_items WHERE restaurant_id = $1 AND is_available = true ORDER BY category_id, name")
        .bind(restaurant_id).fetch_all(&*state.db).await.map_err(|_| actix_web::error::ErrorInternalServerError("DB error"))?;
    #[derive(serde::Serialize)] struct MenuResponse { categories: Vec<MenuCategory>, items: Vec<MenuItem> }
    Ok(HttpResponse::Ok().json(ApiResponse::success(MenuResponse { categories, items })))
}

pub async fn nearby_restaurants(state: web::Data<AppState>, query: web::Query<std::collections::HashMap<String, String>>) -> Result<HttpResponse> {
    let restaurants: Vec<Restaurant> = sqlx::query_as::<_, Restaurant>("SELECT * FROM restaurants WHERE is_active = true AND is_verified = true LIMIT 20")
        .fetch_all(&*state.db).await.map_err(|_| actix_web::error::ErrorInternalServerError("DB error"))?;
    let summaries: Vec<RestaurantSummary> = restaurants.into_iter().map(Into::into).collect();
    Ok(HttpResponse::Ok().json(ApiResponse::success(summaries)))
}
