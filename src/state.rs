use std::{
    collections::HashMap,
    sync::{Arc, Mutex, RwLock},
    time::{Duration, Instant},
};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::{config::AppConfig, models::SchoolProfile};

const META_CACHE_TTL: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<AppConfig>,
    /// Membatasi hashing Argon2id serentak (19 MiB/op) agar aman di STB RAM 2 GB maupun VPS
    pub argon2_semaphore: Arc<Semaphore>,
    /// Pembatas percobaan login & submit form berbasis IP hash (dengan hard cap anti-OOM)
    pub rate_limiter: Arc<Mutex<HashMap<String, (u32, DateTime<Utc>)>>>,
    /// Cache RAM 60 detik untuk school_profile (otomatis dibersihkan saat admin menyimpan)
    pub profile_cache: Arc<RwLock<Option<(Instant, SchoolProfile)>>>,
    /// Cache RAM 60 detik untuk site_settings (otomatis dibersihkan saat admin menyimpan)
    pub settings_cache: Arc<RwLock<Option<(Instant, HashMap<String, String>)>>>,
}

impl AppState {
    pub fn new(db: PgPool, config: AppConfig) -> Self {
        let max_conc = config.argon2_max_concurrent;
        Self {
            db,
            config: Arc::new(config),
            argon2_semaphore: Arc::new(Semaphore::new(max_conc)),
            rate_limiter: Arc::new(Mutex::new(HashMap::new())),
            profile_cache: Arc::new(RwLock::new(None)),
            settings_cache: Arc::new(RwLock::new(None)),
        }
    }

    pub fn get_cached_profile(&self) -> Option<SchoolProfile> {
        let guard = self.profile_cache.read().unwrap_or_else(|e| e.into_inner());
        if let Some((ts, ref prof)) = *guard {
            if ts.elapsed() < META_CACHE_TTL {
                return Some(prof.clone());
            }
        }
        None
    }

    pub fn set_cached_profile(&self, profile: SchoolProfile) {
        let mut guard = self.profile_cache.write().unwrap_or_else(|e| e.into_inner());
        *guard = Some((Instant::now(), profile));
    }

    pub fn invalidate_profile_cache(&self) {
        let mut guard = self.profile_cache.write().unwrap_or_else(|e| e.into_inner());
        *guard = None;
    }

    pub fn get_cached_settings(&self) -> Option<HashMap<String, String>> {
        let guard = self.settings_cache.read().unwrap_or_else(|e| e.into_inner());
        if let Some((ts, ref map)) = *guard {
            if ts.elapsed() < META_CACHE_TTL {
                return Some(map.clone());
            }
        }
        None
    }

    pub fn set_cached_settings(&self, map: HashMap<String, String>) {
        let mut guard = self.settings_cache.write().unwrap_or_else(|e| e.into_inner());
        *guard = Some((Instant::now(), map));
    }

    pub fn invalidate_settings_cache(&self) {
        let mut guard = self.settings_cache.write().unwrap_or_else(|e| e.into_inner());
        *guard = None;
    }

    pub fn check_rate_limit(&self, key: &str, max_attempts: u32, window_secs: i64) -> bool {
        let now = Utc::now();
        let mut map = self.rate_limiter.lock().unwrap_or_else(|e| e.into_inner());
        // Bersihkan entri kedaluwarsa + hard cap 10.000 entri agar RAM tetap minimal saat serangan bot
        if map.len() > 2000 {
            map.retain(|_, (_, exp)| *exp > now);
            if map.len() > 10_000 {
                map.clear();
            }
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
