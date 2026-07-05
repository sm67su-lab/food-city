use argon2::{password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString}, Argon2};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use sqlx::PgPool;
use tracing::{info, warn};
use uuid::Uuid;
use crate::models::user::*;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct JwtClaims {
    sub: String, email: String, role: String, iat: i64, exp: i64, jti: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct RefreshClaims {
    sub: String, token_version: i64, exp: i64, jti: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Invalid credentials")] InvalidCredentials,
    #[error("User not found")] UserNotFound,
    #[error("Email already registered")] EmailExists,
    #[error("Phone already registered")] PhoneExists,
    #[error("Account is disabled")] AccountDisabled,
    #[error("Invalid or expired token")] InvalidToken,
    #[error("Internal error")] Internal,
    #[error("Database error: {0}")] Database(#[from] sqlx::Error),
}

pub async fn register(pool: &PgPool, req: &CreateUserRequest) -> Result<AuthResponse, AuthError> {
    if sqlx::query_as::<_, (Uuid,)>("SELECT id FROM users WHERE email = $1").bind(&req.email).fetch_optional(pool).await?.is_some() {
        return Err(AuthError::EmailExists);
    }
    if let Some(phone) = &req.phone {
        if sqlx::query_as::<_, (Uuid,)>("SELECT id FROM users WHERE phone = $1").bind(phone).fetch_optional(pool).await?.is_some() {
            return Err(AuthError::PhoneExists);
        }
    }
    let password_hash = hash_password(&req.password)?;
    let user_id = Uuid::new_v7();
    let role_str = format!("{:?}", req.role.clone().unwrap_or_default()).to_lowercase();

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (id, email, password_hash, phone, first_name, last_name, role) VALUES ($1, $2, $3, $4, $5, $6, $7::user_role) RETURNING *"
    )
    .bind(user_id).bind(&req.email).bind(&password_hash).bind(&req.phone).bind(&req.first_name).bind(&req.last_name).bind(&role_str)
    .fetch_one(pool).await?;

    info!("User registered: {}", user_id);
    let (access_token, refresh_token) = generate_token_pair(&user, pool).await?;
    Ok(AuthResponse { user: user.into(), access_token, refresh_token, expires_in: 900 })
}

pub async fn login(pool: &PgPool, req: &LoginRequest) -> Result<AuthResponse, AuthError> {
    let user: Option<User> = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1 AND is_active = true")
        .bind(&req.email).fetch_optional(pool).await?;
    let user = user.ok_or(AuthError::InvalidCredentials)?;
    if !verify_password(&req.password, &user.password_hash)? {
        warn!("Failed login: {}", user.id);
        return Err(AuthError::InvalidCredentials);
    }
    let (access_token, refresh_token) = generate_token_pair(&user, pool).await?;
    Ok(AuthResponse { user: user.into(), access_token, refresh_token, expires_in: 900 })
}

pub async fn refresh_token(pool: &PgPool, refresh_token_str: &str, jwt_refresh_secret: &str) -> Result<(String, String), AuthError> {
    let claims = decode::<RefreshClaims>(refresh_token_str, &DecodingKey::from_secret(jwt_refresh_secret.as_bytes()), &Validation::default())
        .map_err(|_| AuthError::InvalidToken)?.claims;
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidToken)?;
    let stored: Option<(String,)> = sqlx::query_as(
        "SELECT token_hash FROM refresh_tokens WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > NOW()")
        .bind(user_id).fetch_optional(pool).await?;
    if stored.is_none() { return Err(AuthError::InvalidToken); }
    let user: Option<User> = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1 AND is_active = true")
        .bind(user_id).fetch_optional(pool).await?;
    let user = user.ok_or(AuthError::UserNotFound)?;
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1").bind(user_id).execute(pool).await?;
    generate_token_pair(&user, pool).await
}

pub async fn logout(pool: &PgPool, user_id: Uuid) -> Result<(), AuthError> {
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1").bind(user_id).execute(pool).await?;
    info!("User logged out: {}", user_id); Ok(())
}

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default().hash_password(password.as_bytes(), &salt).map(|h| h.to_string()).map_err(|_| AuthError::Internal)
}

fn verify_password(password: &str, hash: &str) -> Result<bool, AuthError> {
    let parsed_hash = PasswordHash::new(hash).map_err(|_| AuthError::Internal)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

async fn generate_token_pair(user: &User, pool: &PgPool) -> Result<(String, String), AuthError> {
    let now = Utc::now();
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev_secret".to_string());
    let jwt_refresh_secret = std::env::var("JWT_REFRESH_SECRET").unwrap_or_else(|_| "dev_refresh_secret".to_string());
    let access_claims = JwtClaims {
        sub: user.id.to_string(), email: user.email.clone(), role: format!("{:?}", user.role).to_lowercase(),
        iat: now.timestamp(), exp: (now + Duration::seconds(900)).timestamp(), jti: Uuid::new_v4().to_string(),
    };
    let access_token = encode(&Header::default(), &access_claims, &EncodingKey::from_secret(jwt_secret.as_bytes()))
        .map_err(|_| AuthError::Internal)?;
    let refresh_jti = Uuid::new_v4();
    let refresh_claims = RefreshClaims {
        sub: user.id.to_string(), token_version: 1,
        exp: (now + Duration::seconds(604800)).timestamp(), jti: refresh_jti.to_string(),
    };
    let refresh_token_str = encode(&Header::default(), &refresh_claims, &EncodingKey::from_secret(jwt_refresh_secret.as_bytes()))
        .map_err(|_| AuthError::Internal)?;
    let token_hash = format!("{:x}", md5::compute(refresh_jti.to_string()));
    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user.id).bind(&token_hash).bind(now + Duration::seconds(604800))
        .execute(pool).await?;
    Ok((access_token, refresh_token_str))
}

mod md5 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    pub fn compute(data: String) -> [u8; 16] {
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        let hash = hasher.finish();
        let mut result = [0u8; 16];
        result[..8].copy_from_slice(&hash.to_le_bytes());
        result
    }
}

#[derive(Debug, Clone)]
pub struct TokenUserInfo { pub user_id: Uuid, pub email: String, pub role: String }

pub fn validate_access_token(token: &str, jwt_secret: &str) -> Result<TokenUserInfo, AuthError> {
    let claims = decode::<JwtClaims>(token, &DecodingKey::from_secret(jwt_secret.as_bytes()), &Validation::default())
        .map_err(|_| AuthError::InvalidToken)?.claims;
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidToken)?;
    Ok(TokenUserInfo { user_id, email: claims.email, role: claims.role })
}
