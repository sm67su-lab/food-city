use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "payment_status", rename_all = "snake_case")]
pub enum PaymentStatus { Pending, Processing, Succeeded, Failed, Refunded, PartiallyRefunded }

impl PaymentStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(self, PaymentStatus::Succeeded | PaymentStatus::Failed | PaymentStatus::Refunded | PaymentStatus::PartiallyRefunded)
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Payment {
    pub id: Uuid, pub order_id: Uuid, pub stripe_payment_intent_id: Option<String>,
    pub amount: f64, pub currency: String, pub status: PaymentStatus,
    pub payment_method: String, pub failure_reason: Option<String>,
    pub metadata: Option<JsonValue>, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod { Card, Wallet, BankTransfer, CashOnDelivery }

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreatePaymentIntentRequest {
    pub order_id: Uuid,
    #[validate(range(min = 0.01))] pub amount: f64,
    pub currency: Option<String>,
    pub payment_method_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PaymentIntentResponse {
    pub client_secret: String, pub payment_intent_id: String,
    pub status: String, pub amount: f64, pub currency: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfirmPaymentRequest { pub payment_intent_id: String }

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Refund {
    pub id: Uuid, pub payment_id: Uuid, pub order_id: Uuid, pub amount: f64,
    pub reason: String, pub status: RefundStatus, pub stripe_refund_id: Option<String>,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "refund_status", rename_all = "snake_case")]
pub enum RefundStatus { Pending, Processing, Succeeded, Failed }

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct RefundRequest {
    pub order_id: Uuid,
    #[validate(range(min = 0.01))] pub amount: Option<f64>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PaymentSummary { pub id: Uuid, pub status: PaymentStatus, pub amount: f64, pub currency: String, pub payment_method: String, pub paid_at: Option<DateTime<Utc>> }

#[derive(Debug, Clone, Deserialize)]
pub struct StripeWebhookPayload { pub id: String, #[serde(rename = "type")] pub event_type: String, pub data: StripeWebhookData }

#[derive(Debug, Clone, Deserialize)]
pub struct StripeWebhookData { pub object: StripePaymentIntent }

#[derive(Debug, Clone, Deserialize)]
pub struct StripePaymentIntent { pub id: String, pub status: String, pub amount: i64, pub currency: String, pub metadata: StripeMetadata }

#[derive(Debug, Clone, Deserialize)]
pub struct StripeMetadata { pub order_id: Option<String>, pub user_id: Option<String> }
