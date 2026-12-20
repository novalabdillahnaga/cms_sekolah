pub mod tabular_ops;
pub mod admin;
pub mod api;
pub mod auth;
pub mod public;

use std::collections::HashMap;
use sqlx::PgPool;
use crate::{
    errors::AppError,
    models::{SchoolProfile, SiteMeta},
    state::AppState,
};

pub async fn load_profile(db: &PgPool) -> Result<SchoolProfile, AppError> {
    sqlx::query_as::<_, SchoolProfile>("SELECT * FROM school_profile WHERE id = 1")
        .fetch_one(db)
        .await
        .map_err(AppError::Database)
}

pub async fn load_site_meta(state: &AppState) -> SiteMeta {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM site_settings")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();
    let map: HashMap<String, String> = rows.into_iter().collect();
    SiteMeta {
        site_meta_title: map
            .get("site_meta_title")
            .cloned()
            .unwrap_or_else(|| "KABAR SDUBA | SD Negeri 2 Baderan".into()),
        site_meta_description: map
            .get("site_meta_description")
            .cloned()
            .unwrap_or_else(|| "Portal resmi SD Negeri 2 Baderan: profil, SPMB, berita, prestasi, galeri, dan layanan digital.".into()),
        simba_url: map
            .get("simba_url")
            .cloned()
            .unwrap_or_else(|| "https://surat.sdn2baderan.my.id".into()),
        simba_label: map
            .get("simba_label")
            .cloned()
            .unwrap_or_else(|| "SIMBA (Persuratan Digital)".into()),
        tryout_url: map
            .get("tryout_url")
            .cloned()
            .unwrap_or_else(|| "https://tkasitubondo.my.id".into()),
        tryout_label: map
            .get("tryout_label")
            .cloned()
            .unwrap_or_else(|| "Portal Tryout & Evaluasi".into()),
        social_youtube: map.get("social_youtube").cloned().unwrap_or_default(),
        social_instagram: map.get("social_instagram").cloned().unwrap_or_default(),
        last_backup_at: map
            .get("last_backup_at")
            .cloned()
            .unwrap_or_else(|| "Belum dijadwalkan".into()),
        base_url: state.config.base_url.clone(),
    }
}
