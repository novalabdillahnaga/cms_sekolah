use std::time::Duration;
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

use crate::{config::AppConfig, security::hash_password, state::AppState};

pub async fn init_pool(cfg: &AppConfig) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .min_connections(cfg.db_min_connections)
        .max_connections(cfg.db_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .max_lifetime(Duration::from_secs(1800))
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Membuat akun Super Admin awal bila tabel users masih kosong dan env SEED_ADMIN_* tersedia
pub async fn ensure_seed_admin(state: &AppState) -> Result<(), String> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await
        .map_err(|e| format!("Gagal cek tabel users: {e}"))?;

    if count.0 > 0 {
        return Ok(());
    }

    if let (Some(email), Some(password)) = (
        state.config.seed_admin_email.clone(),
        state.config.seed_admin_password.clone(),
    ) {
        let name = state
            .config
            .seed_admin_name
            .clone()
            .unwrap_or_else(|| "Super Admin SDN 2 Baderan".into());
        let hash = hash_password(password, &state.argon2_semaphore)
            .await
            .map_err(|e| format!("Gagal hash seed admin: {e}"))?;
        let user_id = Uuid::now_v7();

        sqlx::query(
            "INSERT INTO users (id, full_name, email, password_hash, role_code, is_active) VALUES ($1, $2, $3, $4, 'super_admin', TRUE)"
        )
        .bind(user_id)
        .bind(&name)
        .bind(email.to_lowercase())
        .bind(&hash)
        .execute(&state.db)
        .await
        .map_err(|e| format!("Gagal membuat seed admin: {e}"))?;

        tracing::info!(email = %email, "Akun Super Admin awal berhasil dibuat. Segera ganti password & hapus SEED_ADMIN_PASSWORD dari .env.");
    }
    Ok(())
}

pub async fn write_audit(
    db: &PgPool,
    actor_id: Option<Uuid>,
    actor_label: &str,
    action: &str,
    entity_type: &str,
    entity_id: &str,
    summary: &str,
) {
    let _ = sqlx::query(
        "INSERT INTO audit_logs (id, actor_id, actor_label, action, entity_type, entity_id, summary) VALUES ($1, $2, $3, $4, $5, $6, $7)"
    )
    .bind(Uuid::now_v7())
    .bind(actor_id)
    .bind(actor_label)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(summary)
    .execute(db)
    .await;
}
