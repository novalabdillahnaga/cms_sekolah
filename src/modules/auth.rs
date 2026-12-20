use axum::{
    extract::State,
    http::HeaderMap,
    response::{IntoResponse, Redirect, Response},
    Form,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    db::write_audit,
    errors::AppError,
    middleware::{client_ip_hash, get_current_user, require_auth, verify_csrf},
    modules::load_profile,
    security::{generate_random_hex_token, sha256_hex, verify_password, SESSION_COOKIE_NAME},
    state::AppState,
    templates::{AdminLoginTemplate, HtmlTemplate},
};

#[derive(Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LogoutForm {
    pub csrf_token: String,
}

pub async fn login_page(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Response, AppError> {
    if get_current_user(&state.db, &jar).await.is_some() {
        return Ok(Redirect::to("/admin").into_response());
    }
    let profile = load_profile(&state.db).await?;
    Ok(HtmlTemplate(AdminLoginTemplate {
        school_name: profile.school_name,
        error: None,
    })
    .into_response())
}

pub async fn login_submit(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    let profile = load_profile(&state.db).await?;
    let ip_h = client_ip_hash(&headers);
    let email = form.email.trim().to_lowercase();

    if !state.check_rate_limit(
        &format!("login:{ip_h}:{email}"),
        state.config.login_max_attempts,
        state.config.login_window_seconds,
    ) {
        return Ok(HtmlTemplate(AdminLoginTemplate {
            school_name: profile.school_name,
            error: Some("Terlalu banyak percobaan masuk. Tunggu beberapa menit sebelum mencoba lagi.".into()),
        })
        .into_response());
    }

    let user_row: Option<(Uuid, String, String, String, bool)> = sqlx::query_as(
        "SELECT id, full_name, password_hash, role_code, is_active FROM users WHERE email = $1"
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?;

    let Some((user_id, full_name, password_hash, _role, is_active)) = user_row else {
        return Ok(HtmlTemplate(AdminLoginTemplate {
            school_name: profile.school_name,
            error: Some("Email atau kata sandi tidak sesuai.".into()),
        })
        .into_response());
    };

    if !is_active {
        return Ok(HtmlTemplate(AdminLoginTemplate {
            school_name: profile.school_name,
            error: Some("Akun ini dinonaktifkan. Hubungi Super Admin.".into()),
        })
        .into_response());
    }

    let valid = verify_password(form.password, password_hash, &state.argon2_semaphore).await?;
    if !valid {
        return Ok(HtmlTemplate(AdminLoginTemplate {
            school_name: profile.school_name,
            error: Some("Email atau kata sandi tidak sesuai.".into()),
        })
        .into_response());
    }

    let raw_token = generate_random_hex_token();
    let token_hash = sha256_hex(&raw_token);
    let csrf_token = generate_random_hex_token();
    let expires_at = Utc::now() + Duration::hours(state.config.session_ttl_hours);
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .chars()
        .take(240)
        .collect::<String>();

    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash, csrf_token, ip_hash, user_agent, expires_at) VALUES ($1, $2, $3, $4, $5, $6, $7)"
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(&token_hash)
    .bind(&csrf_token)
    .bind(&ip_h)
    .bind(&ua)
    .bind(expires_at)
    .execute(&state.db)
    .await?;

    let _ = sqlx::query("UPDATE users SET last_login_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(&state.db)
        .await;

    write_audit(
        &state.db,
        Some(user_id),
        &full_name,
        "LOGIN",
        "auth",
        &user_id.to_string(),
        "Masuk ke dashboard admin",
    )
    .await;

    let mut cookie = Cookie::new(SESSION_COOKIE_NAME, raw_token);
    cookie.set_path("/");
    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Lax);
    cookie.set_secure(state.config.cookie_secure);
    cookie.set_max_age(time::Duration::hours(state.config.session_ttl_hours));

    Ok((jar.add(cookie), Redirect::to("/admin?ok=login")).into_response())
}

pub async fn logout_submit(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<LogoutForm>,
) -> Result<Response, AppError> {
    let user = require_auth(&state.db, &jar).await?;
    verify_csrf(&user, &form.csrf_token)?;

    if let Some(c) = jar.get(SESSION_COOKIE_NAME) {
        let token_hash = sha256_hex(c.value());
        let _ = sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(token_hash)
            .execute(&state.db)
            .await;
    }

    write_audit(
        &state.db,
        Some(user.id),
        &user.full_name,
        "LOGOUT",
        "auth",
        &user.id.to_string(),
        "Keluar dari dashboard admin",
    )
    .await;

    let mut remove_cookie = Cookie::new(SESSION_COOKIE_NAME, "");
    remove_cookie.set_path("/");
    Ok((jar.remove(remove_cookie), Redirect::to("/admin/login?ok=logout")).into_response())
}
