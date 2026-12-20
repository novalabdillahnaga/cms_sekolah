use axum::http::HeaderMap;
use axum_extra::extract::CookieJar;
use sqlx::PgPool;

use crate::{
    errors::AppError,
    models::AuthUser,
    security::{sha256_hex, SESSION_COOKIE_NAME},
};

pub async fn get_current_user(db: &PgPool, jar: &CookieJar) -> Option<AuthUser> {
    let raw_token = jar.get(SESSION_COOKIE_NAME)?.value();
    if raw_token.len() < 32 {
        return None;
    }
    let token_hash = sha256_hex(raw_token);
    sqlx::query_as::<_, AuthUser>(
        r#"
        SELECT u.id, u.full_name, u.email, u.role_code, s.csrf_token
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = $1
          AND s.expires_at > NOW()
          AND u.is_active = TRUE
        LIMIT 1
        "#,
    )
    .bind(token_hash)
    .fetch_optional(db)
    .await
    .ok()
    .flatten()
}

pub async fn require_auth(db: &PgPool, jar: &CookieJar) -> Result<AuthUser, AppError> {
    get_current_user(db, jar).await.ok_or(AppError::Unauthorized)
}

pub fn verify_csrf(user: &AuthUser, submitted: &str) -> Result<(), AppError> {
    if submitted.is_empty() || submitted != user.csrf_token {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

pub fn client_ip_hash(headers: &HeaderMap) -> String {
    let ip = headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .unwrap_or("local")
        .trim();
    sha256_hex(ip)
}
