use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Review {
    pub id: Uuid, pub order_id: Uuid, pub customer_id: Uuid, pub restaurant_id: Uuid,
    pub delivery_agent_id: Option<Uuid>, pub restaurant_rating: i16, pub food_rating: i16,
    pub delivery_rating: Option<i16>, pub comment: Option<String>,
    pub is_visible: bool, pub moderation_status: ModerationStatus,
    pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "moderation_status", rename_all = "snake_case")]
pub enum ModerationStatus { Pending, Approved, Rejected }

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateReviewRequest {
    pub order_id: Uuid,
    #[validate(range(min = 1, max = 5))] pub restaurant_rating: i16,
    #[validate(range(min = 1, max = 5))] pub food_rating: i16,
    #[validate(range(min = 1, max = 5))] pub delivery_rating: Option<i16>,
    #[validate(length(max = 1000))] pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewSummary {
    pub restaurant_id: Uuid, pub average_rating: f64, pub food_rating: f64,
    pub delivery_rating: f64, pub total_reviews: i64, pub rating_distribution: RatingDistribution,
}

#[derive(Debug, Clone, Serialize)]
pub struct RatingDistribution { pub five_star: i64, pub four_star: i64, pub three_star: i64, pub two_star: i64, pub one_star: i64 }
