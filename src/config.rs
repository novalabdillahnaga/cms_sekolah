use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub app_env: String,
    pub host: String,
    pub port: u16,
    pub base_url: String,
    pub cookie_secure: bool,
    pub download_use_x_accel: bool,
    pub database_url: String,
    pub db_min_connections: u32,
    pub db_max_connections: u32,
    pub session_ttl_hours: i64,
    pub argon2_max_concurrent: usize,
    pub login_max_attempts: u32,
    pub login_window_seconds: i64,
    pub upload_public_dir: String,
    pub upload_protected_dir: String,
    pub static_dir: String,
    pub max_upload_image_bytes: usize,
    pub max_upload_doc_bytes: usize,
    pub seed_admin_name: Option<String>,
    pub seed_admin_email: Option<String>,
    pub seed_admin_password: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL wajib diisi pada konfigurasi environment".to_string())?;

        Ok(Self {
            app_env: env::var("APP_ENV").unwrap_or_else(|_| "development".into()),
            host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: env::var("APP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3060),
            base_url: env::var("APP_BASE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:3060".into())
                .trim_end_matches('/')
                .to_string(),
            cookie_secure: env::var("COOKIE_SECURE")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
            download_use_x_accel: env::var("DOWNLOAD_USE_X_ACCEL")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
            database_url,
            db_min_connections: env::var("DB_MIN_CONNECTIONS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2),
            db_max_connections: env::var("DB_MAX_CONNECTIONS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8),
            session_ttl_hours: env::var("SESSION_TTL_HOURS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(12),
            argon2_max_concurrent: env::var("ARGON2_MAX_CONCURRENT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2)
                .clamp(1, 4),
            login_max_attempts: env::var("LOGIN_MAX_ATTEMPTS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5),
            login_window_seconds: env::var("LOGIN_WINDOW_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(900),
            upload_public_dir: env::var("UPLOAD_PUBLIC_DIR")
                .unwrap_or_else(|_| "./uploads/public".into()),
            upload_protected_dir: env::var("UPLOAD_PROTECTED_DIR")
                .unwrap_or_else(|_| "./uploads/protected".into()),
            static_dir: env::var("STATIC_DIR").unwrap_or_else(|_| "./static".into()),
            max_upload_image_bytes: env::var("MAX_UPLOAD_IMAGE_BYTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(4 * 1024 * 1024),
            max_upload_doc_bytes: env::var("MAX_UPLOAD_DOC_BYTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(15 * 1024 * 1024),
            seed_admin_name: env::var("SEED_ADMIN_NAME").ok().filter(|s| !s.is_empty()),
            seed_admin_email: env::var("SEED_ADMIN_EMAIL").ok().filter(|s| !s.is_empty()),
            seed_admin_password: env::var("SEED_ADMIN_PASSWORD")
                .ok()
                .filter(|s| !s.is_empty()),
        })
    }
}
