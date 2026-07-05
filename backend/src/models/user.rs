use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "snake_case")]
pub enum UserRole { Customer, RestaurantOwner, DeliveryAgent, Admin }

impl Default for UserRole { fn default() -> Self { UserRole::Customer } }

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct User {
    pub id: Uuid, pub email: String, #[serde(skip_serializing)] pub password_hash: String,
    pub phone: Option<String>, pub first_name: String, pub last_name: String,
    pub role: UserRole, pub email_verified: bool, pub phone_verified: bool,
    pub is_active: bool, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc>,
}

impl User {
    pub fn full_name(&self) -> String { format!("{} {}", self.first_name, self.last_name) }
}

#[derive(Debug, Clone, Serialize)]
pub struct UserProfile {
    pub id: Uuid, pub email: String, pub phone: Option<String>,
    pub first_name: String, pub last_name: String, pub full_name: String,
    pub role: UserRole, pub email_verified: bool, pub created_at: DateTime<Utc>,
}

impl From<User> for UserProfile {
    fn from(user: User) -> Self {
        Self { id: user.id, email: user.email, phone: user.phone,
            first_name: user.first_name.clone(), last_name: user.last_name.clone(),
            full_name: user.full_name(), role: user.role, email_verified: user.email_verified, created_at: user.created_at }
    }
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(email(message = "Invalid email"))] pub email: String,
    #[validate(length(min = 8, message = "Min 8 chars"))] pub password: String,
    #[validate(length(min = 1, max = 100))] pub first_name: String,
    #[validate(length(min = 1, max = 100))] pub last_name: String,
    #[validate(length(min = 10, max = 20))] pub phone: Option<String>,
    pub role: Option<UserRole>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)] pub email: String,
    #[validate(length(min = 1))] pub password: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthResponse {
    pub user: UserProfile, pub access_token: String, pub refresh_token: String, pub expires_in: i64,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 1, max = 100))] pub first_name: Option<String>,
    #[validate(length(min = 1, max = 100))] pub last_name: Option<String>,
    #[validate(length(min = 10, max = 20))] pub phone: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ForgotPasswordRequest { #[validate(email)] pub email: String }

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct StoredAddress {
    pub id: Uuid, pub user_id: Uuid, pub label: Option<String>,
    pub street: String, pub city: String, pub state: String, pub postal_code: String,
    pub country: String, pub latitude: Option<f64>, pub longitude: Option<f64>,
    pub is_default: bool, pub delivery_instructions: Option<String>, pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AddressRequest {
    pub label: Option<String>,
    #[validate(length(min = 1, max = 255))] pub street: String,
    #[validate(length(min = 1, max = 100))] pub city: String,
    #[validate(length(min = 1, max = 100))] pub state: String,
    #[validate(length(min = 1, max = 20))] pub postal_code: String,
    pub country: Option<String>, pub latitude: Option<f64>, pub longitude: Option<f64>,
    pub is_default: Option<bool>, pub delivery_instructions: Option<String>,
}
