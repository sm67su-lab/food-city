use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct MenuCategory {
    pub id: Uuid, pub restaurant_id: Uuid, pub name: String,
    pub description: Option<String>, pub sort_order: i32, pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct MenuItem {
    pub id: Uuid, pub restaurant_id: Uuid, pub category_id: Option<Uuid>,
    pub name: String, pub description: Option<String>, pub price: f64,
    pub image_url: Option<String>, pub is_available: bool, pub is_vegetarian: bool,
    pub is_vegan: bool, pub is_gluten_free: bool, pub spice_level: Option<i16>,
    pub preparation_time: i32, pub calories: Option<i32>,
    pub ingredients: Option<Vec<String>>, pub allergens: Option<Vec<String>>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateMenuItemRequest {
    pub category_id: Option<Uuid>,
    #[validate(length(min = 1, max = 255))] pub name: String,
    pub description: Option<String>,
    #[validate(range(min = 0.01))] pub price: f64,
    pub image_url: Option<String>,
    pub is_vegetarian: Option<bool>, pub is_vegan: Option<bool>, pub is_gluten_free: Option<bool>,
    #[validate(range(min = 0, max = 5))] pub spice_level: Option<i16>,
    pub preparation_time: Option<i32>, pub calories: Option<i32>,
    pub ingredients: Option<Vec<String>>, pub allergens: Option<Vec<String>>,
    pub options: Option<Vec<MenuItemOptionRequest>>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct MenuItemOption {
    pub id: Uuid, pub menu_item_id: Uuid, pub name: String,
    pub is_required: bool, pub max_selections: i32, pub sort_order: i32,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct MenuItemOptionRequest {
    #[validate(length(min = 1, max = 100))] pub name: String,
    pub is_required: Option<bool>,
    #[validate(range(min = 1))] pub max_selections: Option<i32>,
    #[validate(length(min = 1))] pub choices: Vec<MenuItemOptionChoiceRequest>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct MenuItemOptionChoice {
    pub id: Uuid, pub option_id: Uuid, pub name: String, pub additional_price: f64,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct MenuItemOptionChoiceRequest {
    #[validate(length(min = 1, max = 100))] pub name: String,
    #[validate(range(min = 0.0))] pub additional_price: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MenuItemDetail {
    #[serde(flatten)] pub item: MenuItem,
    pub options: Vec<MenuItemOptionWithChoices>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MenuItemOptionWithChoices {
    #[serde(flatten)] pub option: MenuItemOption,
    pub choices: Vec<MenuItemOptionChoice>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateAvailabilityRequest { pub is_available: bool }
