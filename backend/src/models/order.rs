use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "order_status", rename_all = "snake_case")]
pub enum OrderStatus { Pending, Confirmed, Preparing, Ready, OutForDelivery, Delivered, Cancelled }

impl OrderStatus {
    pub fn can_cancel(&self) -> bool { matches!(self, OrderStatus::Pending | OrderStatus::Confirmed) }
    pub fn is_terminal(&self) -> bool { matches!(self, OrderStatus::Delivered | OrderStatus::Cancelled) }
    pub fn display_name(&self) -> &'static str {
        match self { OrderStatus::Pending => "Pending", OrderStatus::Confirmed => "Confirmed",
            OrderStatus::Preparing => "Preparing", OrderStatus::Ready => "Ready for Pickup",
            OrderStatus::OutForDelivery => "Out for Delivery", OrderStatus::Delivered => "Delivered",
            OrderStatus::Cancelled => "Cancelled" }
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Order {
    pub id: Uuid, pub order_number: String, pub customer_id: Uuid, pub restaurant_id: Uuid,
    pub delivery_agent_id: Option<Uuid>, pub status: OrderStatus, pub subtotal: f64,
    pub delivery_fee: f64, pub tax: f64, pub discount: f64, pub tip: f64, pub total: f64,
    pub delivery_address: JsonValue, pub special_instructions: Option<String>,
    pub estimated_delivery_time: Option<DateTime<Utc>>, pub actual_delivery_time: Option<DateTime<Utc>>,
    pub cancellation_reason: Option<String>, pub cancelled_by: Option<Uuid>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct OrderItem {
    pub id: Uuid, pub order_id: Uuid, pub menu_item_id: Uuid,
    pub menu_item_name: String, pub menu_item_price: f64, pub quantity: i32,
    pub selected_options: Option<JsonValue>, pub special_instructions: Option<String>,
    pub subtotal: f64, pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateOrderRequest {
    pub idempotency_key: String,
    pub restaurant_id: Uuid, pub address_id: Uuid,
    #[validate(length(min = 1))] pub items: Vec<OrderItemRequest>,
    #[validate(range(min = 0.0))] pub tip: Option<f64>,
    pub special_instructions: Option<String>,
    pub payment_method_id: String,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct OrderItemRequest {
    pub menu_item_id: Uuid,
    #[validate(range(min = 1, max = 100))] pub quantity: i32,
    pub selected_options: Option<Vec<SelectedOptionRequest>>,
    pub special_instructions: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SelectedOptionRequest { pub option_id: Uuid, pub choice_id: Uuid }

#[derive(Debug, Clone, Deserialize)]
pub struct CancelOrderRequest { pub reason: String }

#[derive(Debug, Clone, Deserialize)]
pub struct OrderFilters {
    pub status: Option<OrderStatus>, pub restaurant_id: Option<Uuid>,
    pub from_date: Option<DateTime<Utc>>, pub to_date: Option<DateTime<Utc>>,
    #[serde(flatten)] pub pagination: super::common::PaginationParams,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct OrderStatusHistory {
    pub id: Uuid, pub order_id: Uuid, pub status: OrderStatus,
    pub notes: Option<String>, pub created_by: Option<Uuid>, pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderTrackingInfo {
    pub order_id: Uuid, pub order_number: String, pub status: OrderStatus,
    pub status_display: String, pub restaurant_name: String,
    pub estimated_delivery_time: Option<DateTime<Utc>>,
    pub driver_name: Option<String>, pub driver_phone: Option<String>,
    pub driver_location: Option<DriverLocation>, pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DriverLocation { pub latitude: f64, pub longitude: f64, pub updated_at: DateTime<Utc> }

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOrderStatusRequest { pub status: OrderStatus, pub notes: Option<String> }
