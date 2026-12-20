pub mod config;
pub mod db;
pub mod errors;
pub mod middleware;
pub mod models;
pub mod modules;
pub mod security;
pub mod state;
pub mod templates;

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use tower_http::{
    compression::CompressionLayer,
    services::ServeDir,
    trace::TraceLayer,
};

use crate::{modules::{admin, api, auth, public}, state::AppState};

pub fn build_router(state: AppState) -> Router {
    let static_service = ServeDir::new(&state.config.static_dir);
    let media_service = ServeDir::new(&state.config.upload_public_dir);

    Router::new()
        // === Public SSR Routes ===
        .route("/", get(public::home))
        .route("/profil", get(public::profile_page))
        .route("/akademik", get(public::academic_page))
        .route("/spmb", get(public::spmb_page))
        .route("/berita", get(public::news_list))
        .route("/berita/:slug", get(public::news_detail))
        .route("/pengumuman", get(public::announcements_page))
        .route("/agenda", get(public::events_page))
        .route("/prestasi", get(public::achievements_page))
        .route("/galeri", get(public::galleries_page))
        .route("/galeri/:slug", get(public::gallery_detail))
        .route("/karya-siswa", get(public::student_works_page))
        .route("/unduhan", get(public::documents_page))
        .route("/unduhan/:id/file", get(public::download_document))
        .route("/kontak", get(public::contact_page).post(public::submit_contact))
        .route("/cari", get(public::search_page))
        // === SEO & Health ===
        .route("/robots.txt", get(public::robots_txt))
        .route("/sitemap.xml", get(public::sitemap_xml))
        .route("/rss.xml", get(public::rss_xml))
        .route("/health/live", get(public::health_live))
        .route("/health/ready", get(public::health_ready))
        // === Auth ===
        .route("/admin/login", get(auth::login_page).post(auth::login_submit))
        .route("/admin/logout", post(auth::logout_submit))
        // === Admin Vuexy SSR Routes ===
        .route("/admin", get(admin::dashboard))
        .route("/admin/berita", get(admin::news_list).post(admin::news_save))
        .route("/admin/berita/baru", get(admin::news_new_form))
        .route("/admin/berita/:id/edit", get(admin::news_edit_form))
        .route("/admin/pengumuman", get(admin::announcements_page).post(admin::announcements_create))
        .route("/admin/agenda", get(admin::events_page).post(admin::events_create))
        .route("/admin/spmb", get(admin::spmb_form).post(admin::spmb_update))
        .route("/admin/profil", get(admin::profile_form).post(admin::profile_update))
        .route("/admin/prestasi", get(admin::achievements_page).post(admin::achievements_create))
        .route("/admin/unduhan", get(admin::documents_page).post(admin::documents_upload))
        .route("/admin/pesan", get(admin::messages_page))
        .route("/admin/pesan/:id/moderasi", post(admin::message_moderate))
        .route("/admin/pengaturan", get(admin::settings_page))
        .route("/admin/pengguna", post(admin::users_create))
        // === Versioned REST API ===
        .route("/api/v1/public/news", get(api::public_news_json))
        .route("/api/v1/admin/media/upload", post(api::admin_media_upload))
        // === Local Fallback Static/Media (Production dilayani langsung oleh Nginx) ===
        .nest_service("/static", static_service)
        .nest_service("/media", media_service)
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
