use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "delivery_status", rename_all = "snake_case")]
pub enum DeliveryStatus { Unassigned, Assigned, PickedUp, InTransit, Arrived, Delivered, Failed }

impl DeliveryStatus {
    pub fn display_name(&self) -> &'static str {
        match self { DeliveryStatus::Unassigned => "Looking for driver", DeliveryStatus::Assigned => "Driver assigned",
            DeliveryStatus::PickedUp => "Order picked up", DeliveryStatus::InTransit => "On the way",
            DeliveryStatus::Arrived => "Driver arrived", DeliveryStatus::Delivered => "Delivered",
            DeliveryStatus::Failed => "Delivery failed" }
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Delivery {
    pub id: Uuid, pub order_id: Uuid, pub delivery_agent_id: Option<Uuid>,
    pub pickup_latitude: Option<f64>, pub pickup_longitude: Option<f64>,
    pub dropoff_latitude: Option<f64>, pub dropoff_longitude: Option<f64>,
    pub current_latitude: Option<f64>, pub current_longitude: Option<f64>,
    pub status: DeliveryStatus,
    pub estimated_pickup_time: Option<DateTime<Utc>>, pub estimated_delivery_time: Option<DateTime<Utc>>,
    pub actual_pickup_time: Option<DateTime<Utc>>, pub actual_delivery_time: Option<DateTime<Utc>>,
    pub delivery_proof_photo_url: Option<String>, pub failure_reason: Option<String>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DriverLocationUpdate { pub delivery_id: Uuid, pub latitude: f64, pub longitude: f64, pub timestamp: DateTime<Utc> }

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct DeliveryAgent {
    pub id: Uuid, pub user_id: Uuid, pub vehicle_type: VehicleType,
    pub license_plate: Option<String>, pub is_available: bool,
    pub current_latitude: Option<f64>, pub current_longitude: Option<f64>,
    pub rating: f64, pub rating_count: i32, pub total_deliveries: i32, pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "vehicle_type", rename_all = "snake_case")]
pub enum VehicleType { Bicycle, Motorcycle, Car, Van }
