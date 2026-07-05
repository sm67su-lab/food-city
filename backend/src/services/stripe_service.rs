use chrono::Utc;
use serde_json::json;
use sqlx::PgPool;
use tracing::{debug, error, info, warn};
use uuid::Uuid;
use crate::models::payment::*;

#[derive(Debug, thiserror::Error)]
pub enum StripeError {
    #[error("Stripe API error: {0}")] ApiError(String),
    #[error("Payment failed: {0}")] PaymentFailed(String),
    #[error("Database error: {0}")] Database(#[from] sqlx::Error),
    #[error("Internal error")] Internal,
}

pub async fn create_payment_intent(pool: &PgPool, stripe_secret_key: &str, req: &CreatePaymentIntentRequest, user_id: Uuid) -> Result<PaymentIntentResponse, StripeError> {
    let client = reqwest::Client::new();
    let amount_cents = (req.amount * 100.0) as i64;
    let currency = req.currency.as_deref().unwrap_or("usd");
    let form_data = [
        ("amount", amount_cents.to_string()), ("currency", currency.to_string()),
        ("payment_method", req.payment_method_id.clone()), ("confirmation_method", "manual".to_string()),
        ("capture_method", "manual".to_string()),
        ("metadata[order_id]", req.order_id.to_string()), ("metadata[user_id]", user_id.to_string()),
    ];
    let response = client.post("https://api.stripe.com/v1/payment_intents")
        .header("Authorization", format!("Bearer {}", stripe_secret_key))
        .header("Idempotency-Key", format!("pi_{}_{}", req.order_id, user_id))
        .form(&form_data).send().await.map_err(|e| StripeError::ApiError(e.to_string()))?;
    let body = response.json::<serde_json::Value>().await.map_err(|e| StripeError::ApiError(e.to_string()))?;
    let client_secret = body["client_secret"].as_str().ok_or(StripeError::Internal)?.to_string();
    let payment_intent_id = body["id"].as_str().ok_or(StripeError::Internal)?.to_string();
    sqlx::query("INSERT INTO payments (id, order_id, stripe_payment_intent_id, amount, currency, status, payment_method) VALUES ($1, $2, $3, $4, $5, 'pending', 'card')")
        .bind(Uuid::new_v4()).bind(req.order_id).bind(&payment_intent_id).bind(req.amount).bind(currency)
        .execute(pool).await.map_err(StripeError::Database)?;
    Ok(PaymentIntentResponse { client_secret, payment_intent_id, status: "requires_confirmation".to_string(), amount: req.amount, currency: currency.to_string() })
}

pub async fn handle_webhook(pool: &PgPool, payload: &StripeWebhookPayload) -> Result<(), StripeError> {
    debug!("Stripe webhook: {}", payload.event_type);
    match payload.event_type.as_str() {
        "payment_intent.succeeded" => {
            let pi = &payload.data.object;
            if let Some(order_id_str) = &pi.metadata.order_id {
                if let Ok(order_id) = Uuid::parse_str(order_id_str) {
                    sqlx::query("UPDATE payments SET status = 'succeeded' WHERE stripe_payment_intent_id = $1").bind(&pi.id).execute(pool).await.ok();
                    sqlx::query("UPDATE orders SET status = 'confirmed' WHERE id = $1").bind(order_id).execute(pool).await.ok();
                    info!("Payment succeeded for order {}", order_id);
                }
            }
        }
        "payment_intent.payment_failed" => {
            let pi = &payload.data.object;
            sqlx::query("UPDATE payments SET status = 'failed', failure_reason = $1 WHERE stripe_payment_intent_id = $2")
                .bind(&pi.status).bind(&pi.id).execute(pool).await.ok();
            warn!("Payment failed: {}", pi.id);
        }
        _ => { debug!("Unhandled Stripe event: {}", payload.event_type); }
    }
    Ok(())
}
