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


fn is_private_or_local_host(host_no_port: &str) -> bool {
    let h = host_no_port.trim().to_ascii_lowercase();
    if h.is_empty()
        || h == "localhost"
        || h == "::1"
        || h == "[::1]"
        || h.starts_with("127.")
        || h.starts_with("192.168.")
        || h.starts_with("10.")
        || h.ends_with(".local")
        || h.ends_with(".localhost")
    {
        return true;
    }
    if let Some(rest) = h.strip_prefix("172.") {
        if let Some(oct) = rest.split('.').next().and_then(|s| s.parse::<u8>().ok()) {
            if (16..=31).contains(&oct) {
                return true;
            }
        }
    }
    if h.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return true;
    }
    false
}

/// Menentukan public base URL (https://domain.com) secara otomatis dari header Reverse Proxy
/// (Nginx / Cloudflare Tunnel / aaPanel) agar metadata Open Graph (og:image, og:url, canonical,
/// sitemap, rss) selalu memakai domain publik HTTPS yang dapat dibaca WhatsApp, Facebook, X & Telegram.
pub fn resolve_public_base_url(configured: &str, headers: &HeaderMap) -> String {
    let fallback = configured.trim().trim_end_matches('/');

    let raw_host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get("host"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("");

    let host_clean: String = raw_host
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        .collect();

    let host_no_port = if host_clean.starts_with('[') {
        host_clean.as_str()
    } else {
        host_clean.split(':').next().unwrap_or("")
    };

    if !host_clean.is_empty() && !is_private_or_local_host(host_no_port) {
        let cf_https = headers
            .get("cf-visitor")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_ascii_lowercase().contains("https"))
            .unwrap_or(false);
        let xf_proto = headers
            .get("x-forwarded-proto")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let xf_ssl = headers
            .get("x-forwarded-ssl")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().eq_ignore_ascii_case("on"))
            .unwrap_or(false);
        let fwd_https = headers
            .get("forwarded")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_ascii_lowercase().contains("proto=https"))
            .unwrap_or(false);
        let has_cf = headers.contains_key("cf-ray") || headers.contains_key("cf-connecting-ip");

        let is_https = cf_https
            || xf_proto == "https"
            || xf_ssl
            || fwd_https
            || has_cf
            || !host_clean.contains(':')
            || fallback.starts_with("https://");

        let scheme = if is_https { "https" } else { "http" };
        let clean_host = host_clean
            .strip_suffix(":443")
            .or_else(|| host_clean.strip_suffix(":80"))
            .unwrap_or(&host_clean);
        return format!("{scheme}://{clean_host}");
    }

    fallback.to_string()
}
