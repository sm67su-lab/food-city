use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Cart {
    pub id: Uuid, pub user_id: Uuid, pub restaurant_id: Option<Uuid>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct CartItem {
    pub id: Uuid, pub cart_id: Uuid, pub menu_item_id: Uuid,
    pub quantity: i32, pub selected_options: Option<JsonValue>,
    pub special_instructions: Option<String>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AddCartItemRequest {
    pub restaurant_id: Uuid, pub menu_item_id: Uuid,
    #[validate(range(min = 1, max = 50))] pub quantity: i32,
    pub selected_options: Option<Vec<CartItemOptionRequest>>,
    pub special_instructions: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CartItemOptionRequest { pub option_id: Uuid, pub choice_id: Uuid }

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateCartItemRequest { #[validate(range(min = 1, max = 50))] pub quantity: i32 }
