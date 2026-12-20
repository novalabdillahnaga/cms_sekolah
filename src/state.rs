use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use tokio::sync::Semaphore;
use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<AppConfig>,
    /// Membatasi hashing Argon2id serentak (19 MiB/op) agar aman di STB RAM 2 GB
    pub argon2_semaphore: Arc<Semaphore>,
    /// Pembatas percobaan login & submit form berbasis IP hash
    pub rate_limiter: Arc<Mutex<HashMap<String, (u32, DateTime<Utc>)>>>,
}

impl AppState {
    pub fn new(db: PgPool, config: AppConfig) -> Self {
        let max_conc = config.argon2_max_concurrent;
        Self {
            db,
            config: Arc::new(config),
            argon2_semaphore: Arc::new(Semaphore::new(max_conc)),
            rate_limiter: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check_rate_limit(&self, key: &str, max_attempts: u32, window_secs: i64) -> bool {
        let now = Utc::now();
        let mut map = self.rate_limiter.lock().unwrap_or_else(|e| e.into_inner());
        // Bersihkan entri kedaluwarsa agar memori tetap minimal
        if map.len() > 2000 {
            map.retain(|_, (_, exp)| *exp > now);
        }
        let entry = map
            .entry(key.to_string())
            .or_insert((0, now + chrono::Duration::seconds(window_secs)));
        if entry.1 <= now {
            *entry = (1, now + chrono::Duration::seconds(window_secs));
            return true;
        }
        if entry.0 >= max_attempts {
            return false;
        }
        entry.0 += 1;
        true
    }
}
